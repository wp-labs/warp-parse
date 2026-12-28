//! Idempotent work-root seeding.
//!
//! Replaces the container-entrypoint shell loop that initialized `/data` from
//! `/seed`:
//!
//! ```sh
//! for d in conf connectors topology/sources models topology/sinks; do
//!   [ -d "/data/$d" ] && continue
//!   mkdir -p "/data/$d" && cp -R "/seed/$d/." "/data/$d/"
//! done
//! ```
//!
//! Semantics:
//! - managed directories come from [`crate::project_remote::managed_dirs`], so
//!   they cannot drift from `project_remote` sync;
//! - an existing target directory (even an empty one) is skipped entirely — no
//!   files are filled in or overwritten;
//! - a missing target is copied wholesale from the seed directory (or created
//!   empty when the seed has no such entry);
//! - site-local files such as `wparse.local.toml` follow the same
//!   missing-only rule.

use std::fs;
use std::path::{Path, PathBuf};

use crate::compat::UvsFrom;
use orion_error::conversion::ToStructError;
use wp_error::run_error::{RunReason, RunResult};
use wp_log::info_ctrl;

use crate::project_remote::{copy_path, managed_dirs};
use crate::LOCAL_CONF_FILE;

/// Top-level site-local files copied from the seed only when absent.
const SITE_LOCAL_FILES: &[&str] = &[LOCAL_CONF_FILE];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeedReport {
    pub copied_dirs: Vec<String>,
    pub created_empty_dirs: Vec<String>,
    pub skipped_dirs: Vec<String>,
    pub copied_files: Vec<String>,
    pub skipped_files: Vec<String>,
}

enum DirPlan {
    Skip,
    Copy(PathBuf),
    CreateEmpty,
}

/// Bootstrap `work_root` from `seed_dir`.
///
/// Existing managed directories and site-local files are never modified. The
/// operation is idempotent: a second call with the same seed is a no-op once
/// every target exists.
pub fn bootstrap<P: AsRef<Path>, S: AsRef<Path>>(
    work_root: P,
    seed_dir: S,
) -> RunResult<SeedReport> {
    let work_root = work_root.as_ref();
    let seed_dir = seed_dir.as_ref();

    if seed_dir.as_os_str().is_empty() {
        return Err(seed_err("seed directory must not be empty"));
    }
    let seed_meta = fs::metadata(seed_dir).map_err(|e| {
        seed_err_source(
            format!("stat seed directory {} failed", seed_dir.display()),
            e,
        )
    })?;
    if !seed_meta.is_dir() {
        return Err(seed_err(format!(
            "seed path {} is not a directory",
            seed_dir.display()
        )));
    }

    // Validate / plan every managed directory before touching the work root,
    // so a malformed seed layout cannot leave a partial bootstrap behind.
    let mut plans = Vec::with_capacity(managed_dirs().len());
    for dir in managed_dirs() {
        let target = work_root.join(dir);
        if path_exists(&target)? {
            plans.push(DirPlan::Skip);
            continue;
        }
        let source = seed_dir.join(dir);
        match metadata_opt(&source)? {
            Some(meta) if meta.file_type().is_dir() => plans.push(DirPlan::Copy(source)),
            Some(_) => {
                return Err(seed_err(format!(
                    "seed entry {} for managed directory '{}' is not a directory",
                    source.display(),
                    dir
                )));
            }
            None => plans.push(DirPlan::CreateEmpty),
        }
    }

    fs::create_dir_all(work_root).map_err(|e| {
        seed_err_source(
            format!("create work root {} failed", work_root.display()),
            e,
        )
    })?;

    let mut report = SeedReport::default();
    for (dir, plan) in managed_dirs().iter().zip(plans) {
        match plan {
            DirPlan::Skip => report.skipped_dirs.push((*dir).to_string()),
            DirPlan::Copy(source) => {
                copy_path(&source, &work_root.join(dir))?;
                report.copied_dirs.push((*dir).to_string());
            }
            DirPlan::CreateEmpty => {
                fs::create_dir_all(work_root.join(dir)).map_err(|e| {
                    seed_err_source(
                        format!("create {} failed", work_root.join(dir).display()),
                        e,
                    )
                })?;
                report.created_empty_dirs.push((*dir).to_string());
            }
        }
    }

    for file in SITE_LOCAL_FILES {
        let target = work_root.join(file);
        if path_exists(&target)? {
            report.skipped_files.push((*file).to_string());
            continue;
        }
        let source = seed_dir.join(file);
        if metadata_opt(&source)?.is_some() {
            copy_path(&source, &target)?;
            report.copied_files.push((*file).to_string());
        }
    }

    info_ctrl!(
        "seed bootstrap work_root={} seed={} copied_dirs={:?} created_empty_dirs={:?} skipped_dirs={:?} copied_files={:?} skipped_files={:?}",
        work_root.display(),
        seed_dir.display(),
        report.copied_dirs,
        report.created_empty_dirs,
        report.skipped_dirs,
        report.copied_files,
        report.skipped_files
    );
    Ok(report)
}

/// Detect any existing entry, including a broken symlink.
fn path_exists(path: &Path) -> RunResult<bool> {
    Ok(metadata_opt(path)?.is_some())
}

/// `symlink_metadata` that treats `NotFound` as `None` but surfaces other I/O
/// errors (for example permission denied on a parent directory).
fn metadata_opt(path: &Path) -> RunResult<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(seed_err_source(
            format!("stat {} failed", path.display()),
            err,
        )),
    }
}

fn seed_err(detail: impl Into<String>) -> wp_error::RunError {
    RunReason::from_conf().to_err().with_detail(detail)
}

fn seed_err_source<E>(detail: impl Into<String>, source: E) -> wp_error::RunError
where
    E: std::error::Error + Send + Sync + 'static,
{
    RunReason::from_conf()
        .to_err()
        .with_detail(detail)
        .with_source(source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(path, content).expect("write file");
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).expect("read file")
    }

    fn seed_fixture(root: &Path) {
        write(&root.join("conf/wparse.toml"), "version = \"1.0\"\n");
        write(&root.join("conf/nested/extra.toml"), "x = 1\n");
        write(&root.join("models/wpl/sample.wpl"), "rule sample() {}\n");
        write(&root.join("topology/sources/a.toml"), "a = 1\n");
        write(&root.join("topology/sinks/b.toml"), "b = 1\n");
        write(&root.join("connectors/c.toml"), "c = 1\n");
        write(&root.join(LOCAL_CONF_FILE), "# seed overlay\n");
        write(&root.join("not-managed.txt"), "ignore me\n");
    }

    #[test]
    fn managed_dirs_match_project_remote_definition() {
        assert_eq!(
            managed_dirs(),
            &["conf", "models", "topology", "connectors"]
        );
    }

    #[test]
    fn first_bootstrap_copies_missing_managed_dirs_and_site_file() {
        let temp = tempdir().expect("tempdir");
        let seed = temp.path().join("seed");
        let work = temp.path().join("work");
        seed_fixture(&seed);

        let report = bootstrap(&work, &seed).expect("bootstrap");

        assert_eq!(
            report.copied_dirs,
            ["conf", "models", "topology", "connectors"]
        );
        assert!(report.created_empty_dirs.is_empty());
        assert!(report.skipped_dirs.is_empty());
        assert_eq!(report.copied_files, [LOCAL_CONF_FILE]);
        assert_eq!(read(&work.join("conf/wparse.toml")), "version = \"1.0\"\n");
        assert_eq!(read(&work.join("conf/nested/extra.toml")), "x = 1\n");
        assert_eq!(
            read(&work.join("models/wpl/sample.wpl")),
            "rule sample() {}\n"
        );
        assert_eq!(read(&work.join("topology/sources/a.toml")), "a = 1\n");
        assert_eq!(read(&work.join("connectors/c.toml")), "c = 1\n");
        assert_eq!(read(&work.join(LOCAL_CONF_FILE)), "# seed overlay\n");
        assert!(
            !work.join("not-managed.txt").exists(),
            "non-managed seed files must not be copied"
        );
    }

    #[test]
    fn existing_targets_are_never_modified() {
        let temp = tempdir().expect("tempdir");
        let seed = temp.path().join("seed");
        let work = temp.path().join("work");
        seed_fixture(&seed);

        // Pre-existing empty dirs, a dir with content, and a custom overlay.
        fs::create_dir_all(work.join("models")).expect("empty models dir");
        write(&work.join("conf/kept.toml"), "kept = true\n");
        write(&work.join(LOCAL_CONF_FILE), "# custom overlay\n");

        let report = bootstrap(&work, &seed).expect("bootstrap");

        assert_eq!(report.skipped_dirs, ["conf", "models"]);
        assert_eq!(report.copied_dirs, ["topology", "connectors"]);
        assert_eq!(report.skipped_files, [LOCAL_CONF_FILE]);
        assert!(!report.copied_files.contains(&LOCAL_CONF_FILE.to_string()));
        // Existing empty dir stays empty; seed files are not filled in.
        assert_eq!(fs::read_dir(work.join("models")).unwrap().count(), 0);
        // Existing file is not overwritten.
        assert_eq!(read(&work.join("conf/kept.toml")), "kept = true\n");
        assert!(!work.join("conf/wparse.toml").exists());
        assert_eq!(read(&work.join(LOCAL_CONF_FILE)), "# custom overlay\n");
    }

    #[test]
    fn restart_does_not_restore_deleted_files_inside_existing_dirs() {
        let temp = tempdir().expect("tempdir");
        let seed = temp.path().join("seed");
        let work = temp.path().join("work");
        seed_fixture(&seed);

        bootstrap(&work, &seed).expect("first bootstrap");
        fs::remove_file(work.join("topology/sources/a.toml")).expect("delete seeded file");
        // Change the seed content to prove existing copies are not refreshed.
        write(&seed.join("conf/wparse.toml"), "version = \"9.9\"\n");

        let report = bootstrap(&work, &seed).expect("second bootstrap");

        assert!(report.copied_dirs.is_empty());
        assert_eq!(
            report.skipped_dirs,
            ["conf", "models", "topology", "connectors"]
        );
        assert!(
            !work.join("topology/sources/a.toml").exists(),
            "deleted file inside an existing dir must not be restored"
        );
        assert_eq!(
            read(&work.join("conf/wparse.toml")),
            "version = \"1.0\"\n",
            "existing files must not be refreshed from the seed"
        );
    }

    #[test]
    fn deleted_whole_dir_is_restored_from_seed() {
        let temp = tempdir().expect("tempdir");
        let seed = temp.path().join("seed");
        let work = temp.path().join("work");
        seed_fixture(&seed);

        bootstrap(&work, &seed).expect("first bootstrap");
        fs::remove_dir_all(work.join("models")).expect("delete models dir");
        write(&seed.join("models/wpl/sample.wpl"), "rule updated() {}\n");

        let report = bootstrap(&work, &seed).expect("recover bootstrap");

        assert_eq!(report.copied_dirs, ["models"]);
        assert_eq!(
            read(&work.join("models/wpl/sample.wpl")),
            "rule updated() {}\n"
        );
    }

    #[test]
    fn missing_seed_managed_dir_creates_empty_target() {
        let temp = tempdir().expect("tempdir");
        let seed = temp.path().join("seed");
        let work = temp.path().join("work");
        write(&seed.join("conf/wparse.toml"), "version = \"1.0\"\n");

        let report = bootstrap(&work, &seed).expect("bootstrap");

        assert_eq!(report.copied_dirs, ["conf"]);
        assert_eq!(
            report.created_empty_dirs,
            ["models", "topology", "connectors"]
        );
        for dir in ["models", "topology", "connectors"] {
            assert!(work.join(dir).is_dir(), "{dir} should exist");
            assert_eq!(
                fs::read_dir(work.join(dir)).unwrap().count(),
                0,
                "{dir} should be empty"
            );
        }
    }

    #[test]
    fn malformed_seed_entry_is_rejected_before_copying() {
        let temp = tempdir().expect("tempdir");
        let seed = temp.path().join("seed");
        let work = temp.path().join("work");
        write(&seed.join("conf/wparse.toml"), "version = \"1.0\"\n");
        write(&seed.join("models"), "not a directory\n");

        let err = bootstrap(&work, &seed).expect_err("file at managed dir path must fail");

        assert!(err.to_string().contains("models"), "got: {err}");
        assert!(
            !work.join("conf").exists(),
            "no managed dir should be copied when validation fails"
        );
    }

    #[test]
    fn missing_or_non_directory_seed_is_rejected() {
        let temp = tempdir().expect("tempdir");
        let work = temp.path().join("work");

        let err = bootstrap(&work, temp.path().join("missing-seed"))
            .expect_err("missing seed dir must fail");
        assert!(err.to_string().contains("seed directory"), "got: {err}");

        let seed_file = temp.path().join("seed-file");
        write(&seed_file, "file\n");
        let err = bootstrap(&work, &seed_file).expect_err("seed file must fail");
        assert!(err.to_string().contains("not a directory"), "got: {err}");
        assert!(!work.exists(), "invalid seed must not create the work root");
    }

    #[test]
    fn empty_seed_path_is_rejected() {
        let temp = tempdir().expect("tempdir");
        let err = bootstrap(temp.path().join("work"), "").expect_err("empty seed must fail");
        assert!(err.to_string().contains("must not be empty"), "got: {err}");
    }
}
