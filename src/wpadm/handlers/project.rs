use std::path::Path;
use std::str::FromStr;

use orion_error::conversion::ToStructError;
use orion_variate::EnvDict;
use warp_parse::compat::UvsFrom;
use wp_error::run_error::{RunReason, RunResult};
use wp_proj::project::{checker, init::PrjScope, WarpProject};

use crate::args::{ProjectCheckArgs, ProjectInitArgs};
use crate::handlers::conf::run_conf_update_from_repo;
use crate::handlers::local_conf::ensure_local_admin_api_conf;

pub async fn init_project(args: ProjectInitArgs, dict: &EnvDict) -> RunResult<()> {
    if let Some(seed) = args.seed.as_deref() {
        warp_parse::seed::bootstrap(&args.work_root, seed)?;
        println!("✓ 种子目录初始化完成: {seed}");
    } else {
        WarpProject::init(
            args.work_root.clone(),
            PrjScope::from_str(args.mode.as_deref().unwrap_or("normal"))?,
            dict,
        )?;
    }
    // Create the site-local overlay before any remote sync can replace `conf/`.
    ensure_local_admin_api_conf(Path::new(&args.work_root))?;

    let remote_repo = args
        .repo
        .as_deref()
        .map(str::trim)
        .filter(|repo| !repo.is_empty());
    if let Some(remote_repo) = remote_repo {
        return run_conf_update_from_repo(&args.work_root, remote_repo, args.version.as_deref())
            .await;
    }

    Ok(())
}

pub fn check_project(args: ProjectCheckArgs, dict: &EnvDict) -> RunResult<()> {
    let comps = build_components(&args)?;
    check_project_components(
        &args.work_root,
        comps,
        args.console,
        args.fail_fast,
        args.json,
        args.only_fail,
        dict,
    )
}

pub fn check_project_components(
    work_root: &str,
    comps: checker::CheckComponents,
    console: bool,
    fail_fast: bool,
    json: bool,
    only_fail: bool,
    dict: &EnvDict,
) -> RunResult<()> {
    let project = WarpProject::load(work_root, PrjScope::Normal, dict)?;
    let mut opts = checker::CheckOptions::new(work_root);
    opts.console = console;
    opts.fail_fast = fail_fast;
    opts.json = json;
    opts.only_fail = only_fail;
    checker::check_with(&project, &opts, &comps, dict)
}

fn build_components(args: &ProjectCheckArgs) -> RunResult<checker::CheckComponents> {
    let what = args.what.trim();
    if what.is_empty() || what.eq_ignore_ascii_case("all") {
        return Ok(checker::CheckComponents::default());
    }

    let selections: Vec<_> = what
        .split(',')
        .filter_map(|token| parse_component(token.trim()))
        .collect();

    if selections.is_empty() {
        return Err(RunReason::from_conf()
            .to_err()
            .with_detail(format!("unknown check target: '{}'", args.what)));
    }

    Ok(checker::CheckComponents::default().with_only(selections))
}

fn parse_component(token: &str) -> Option<checker::CheckComponent> {
    match token.to_ascii_lowercase().as_str() {
        "conf" | "config" | "engine" => Some(checker::CheckComponent::Engine),
        "sources" | "source" => Some(checker::CheckComponent::Sources),
        "connectors" | "connector" | "conn" => Some(checker::CheckComponent::Connectors),
        "sinks" | "sink" => Some(checker::CheckComponent::Sinks),
        "wpl" | "rules" | "rule" => Some(checker::CheckComponent::Wpl),
        "oml" => Some(checker::CheckComponent::Oml),
        "wpgen" | "gen" => Some(checker::CheckComponent::Wpgen),
        "all" => None,
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::args::ProjectInitArgs;

    use super::*;
    use git2::{Repository, Signature};
    use rand::{rng, Rng};
    use serial_test::serial;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};
    use wp_config::test_support::ForTest;
    use wp_proj::project::init::PrjScope;

    fn uniq_tmp_dir() -> String {
        let base = std::path::PathBuf::from("./tmp");
        let _ = std::fs::create_dir_all(&base);
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let rnd: u64 = rng().next_u64();
        base.join(format!("wpadm_project_{}_{}", ts, rnd))
            .to_string_lossy()
            .to_string()
    }

    struct RemoteFixture {
        _temp: tempfile::TempDir,
        remote_path: PathBuf,
    }

    fn commit_all(repo: &Repository, message: &str) {
        let mut index = repo.index().expect("open index");
        index
            .add_all(["*"], git2::IndexAddOption::DEFAULT, None)
            .expect("add all");
        index.write().expect("write index");
        let tree_id = index.write_tree().expect("write tree");
        let tree = repo.find_tree(tree_id).expect("find tree");
        let sig = Signature::now("warp-parse-test", "warp-parse@test.local").expect("signature");
        let parent = repo
            .head()
            .ok()
            .and_then(|head| head.target())
            .and_then(|oid| repo.find_commit(oid).ok());
        match parent.as_ref() {
            Some(parent) => repo
                .commit(Some("HEAD"), &sig, &sig, message, &tree, &[parent])
                .expect("commit with parent"),
            None => repo
                .commit(Some("HEAD"), &sig, &sig, message, &tree, &[])
                .expect("initial commit"),
        };
    }

    fn tag_head(repo: &Repository, tag: &str) {
        let obj = repo
            .head()
            .expect("head")
            .peel(git2::ObjectType::Commit)
            .expect("peel head");
        repo.tag_lightweight(tag, &obj, false)
            .expect("create lightweight tag");
    }

    fn rewrite_project_remote_conf(work_root: &Path, repo_url: &str, init_version: &str) {
        let conf_path = work_root.join("conf/wparse.toml");
        let conf = fs::read_to_string(&conf_path).expect("read wparse conf");
        let conf = conf.replace(
            "[project_remote]\nenabled = false\nrepo = \"\"\ninit_version = \"\"\n",
            &format!(
                "[project_remote]\nenabled = true\nrepo = \"{}\"\ninit_version = \"{}\"\n",
                repo_url, init_version
            ),
        );
        fs::write(&conf_path, conf).expect("write wparse conf");
    }

    fn create_remote_fixture(dict: &EnvDict) -> RemoteFixture {
        let temp = tempfile::tempdir().expect("tempdir");
        WarpProject::init(
            temp.path().to_string_lossy().to_string(),
            PrjScope::Full,
            dict,
        )
        .expect("init remote project");

        let repo = Repository::init(temp.path()).expect("init remote repo");
        rewrite_project_remote_conf(
            temp.path(),
            temp.path().to_str().expect("repo path utf8"),
            "1.4.2",
        );
        fs::write(temp.path().join("models/version.txt"), "1.4.2\n").expect("write 1.4.2");
        commit_all(&repo, "release 1.4.2");
        tag_head(&repo, "v1.4.2");

        fs::write(temp.path().join("models/version.txt"), "1.4.3\n").expect("write 1.4.3");
        commit_all(&repo, "release 1.4.3");
        tag_head(&repo, "v1.4.3");
        let remote_path = temp.path().to_path_buf();

        RemoteFixture {
            _temp: temp,
            remote_path,
        }
    }

    fn create_remote_fixture_without_tags(dict: &EnvDict) -> RemoteFixture {
        let temp = tempfile::tempdir().expect("tempdir");
        WarpProject::init(
            temp.path().to_string_lossy().to_string(),
            PrjScope::Full,
            dict,
        )
        .expect("init remote project");

        let repo = Repository::init(temp.path()).expect("init remote repo");
        rewrite_project_remote_conf(
            temp.path(),
            temp.path().to_str().expect("repo path utf8"),
            "",
        );
        fs::write(temp.path().join("models/version.txt"), "head\n").expect("write head marker");
        commit_all(&repo, "initial head");
        let remote_path = temp.path().to_path_buf();

        RemoteFixture {
            _temp: temp,
            remote_path,
        }
    }

    async fn run_remote_init_latest_release_case() {
        let dict = orion_variate::EnvDict::test_default();
        let fixture = create_remote_fixture(&dict);
        let work = uniq_tmp_dir();

        let result = init_project(
            ProjectInitArgs {
                work_root: work.clone(),
                mode: None,
                repo: Some(fixture.remote_path.to_string_lossy().to_string()),
                version: None,
                seed: None,
            },
            &dict,
        )
        .await;
        result.expect("remote init");

        assert_eq!(
            fs::read_to_string(Path::new(&work).join("models/version.txt")).expect("read version"),
            "1.4.3\n"
        );
    }

    async fn run_remote_init_without_release_tags_case() {
        let dict = orion_variate::EnvDict::test_default();
        let fixture = create_remote_fixture_without_tags(&dict);
        let work = uniq_tmp_dir();

        init_project(
            ProjectInitArgs {
                work_root: work.clone(),
                mode: None,
                repo: Some(fixture.remote_path.to_string_lossy().to_string()),
                version: None,
                seed: None,
            },
            &dict,
        )
        .await
        .expect("remote init without tags");

        assert_eq!(
            fs::read_to_string(Path::new(&work).join("models/version.txt")).expect("read version"),
            "head\n"
        );
    }

    #[tokio::test]
    #[serial]
    async fn wpadm_project_init_seed_copies_missing_only() {
        let temp = tempfile::tempdir().expect("tempdir");
        let seed = temp.path().join("seed");
        let work = temp.path().join("work");
        fs::create_dir_all(seed.join("conf")).expect("seed conf");
        fs::write(seed.join("conf/wparse.toml"), "version = \"1.0\"\n").expect("seed conf");
        fs::create_dir_all(seed.join("models/wpl")).expect("seed models");
        fs::write(seed.join("models/wpl/sample.wpl"), "rule sample() {}\n").expect("seed model");
        fs::create_dir_all(seed.join("topology/sources")).expect("seed topology");
        fs::write(seed.join("topology/sources/a.toml"), "a = 1\n").expect("seed source");
        fs::create_dir_all(seed.join("connectors")).expect("seed connectors");
        fs::write(seed.join("connectors/c.toml"), "c = 1\n").expect("seed connector");
        fs::write(seed.join("wparse.local.toml"), "# seed overlay\n").expect("seed overlay");

        // Existing empty dir and custom overlay must be preserved untouched.
        fs::create_dir_all(work.join("models")).expect("existing empty models");
        fs::write(work.join("wparse.local.toml"), "# existing overlay\n")
            .expect("existing overlay");

        init_project(
            ProjectInitArgs {
                work_root: work.to_string_lossy().to_string(),
                seed: Some(seed.to_string_lossy().to_string()),
                ..Default::default()
            },
            &orion_variate::EnvDict::test_default(),
        )
        .await
        .expect("seed init");

        assert_eq!(
            fs::read_dir(work.join("models"))
                .expect("read models")
                .count(),
            0,
            "existing empty dir must stay empty"
        );
        assert_eq!(
            fs::read_to_string(work.join("wparse.local.toml")).expect("read overlay"),
            "# existing overlay\n"
        );
        assert_eq!(
            fs::read_to_string(work.join("conf/wparse.toml")).expect("read conf"),
            "version = \"1.0\"\n"
        );
        assert_eq!(
            fs::read_to_string(work.join("topology/sources/a.toml")).expect("read source"),
            "a = 1\n"
        );
        assert_eq!(
            fs::read_to_string(work.join("connectors/c.toml")).expect("read connector"),
            "c = 1\n"
        );
        assert!(
            !work.join("models/wpl").exists(),
            "seed content must not be copied into an existing dir"
        );
        assert!(
            !work.join("conf/wpgen.toml").exists(),
            "--seed must not run the default skeleton init"
        );
    }

    #[tokio::test]
    #[serial]
    async fn wpadm_project_init_seed_creates_default_overlay_when_seed_lacks_it() {
        let temp = tempfile::tempdir().expect("tempdir");
        let seed = temp.path().join("seed");
        let work = temp.path().join("work");
        fs::create_dir_all(seed.join("conf")).expect("seed conf");
        fs::write(seed.join("conf/wparse.toml"), "version = \"1.0\"\n")
            .expect("seed engine config");

        init_project(
            ProjectInitArgs {
                work_root: work.to_string_lossy().to_string(),
                seed: Some(seed.to_string_lossy().to_string()),
                ..Default::default()
            },
            &orion_variate::EnvDict::test_default(),
        )
        .await
        .expect("seed init");

        let overlay =
            fs::read_to_string(work.join("wparse.local.toml")).expect("read local overlay");
        assert!(overlay.contains("[admin_api]"));
        assert!(
            !work.join("conf/wpgen.toml").exists(),
            "--seed must not create default skeleton files"
        );
    }

    async fn run_seed_with_remote_case() {
        let dict = orion_variate::EnvDict::test_default();
        let fixture = create_remote_fixture(&dict);
        let temp = tempfile::tempdir().expect("tempdir");
        let seed = temp.path().join("seed");
        let work = temp.path().join("work");
        fs::create_dir_all(seed.join("conf")).expect("seed conf");
        fs::write(seed.join("conf/wparse.toml"), "version = \"1.0\"\n").expect("seed conf");
        fs::create_dir_all(seed.join("models")).expect("seed models");
        fs::write(seed.join("models/version.txt"), "seed\n").expect("seed version");
        fs::write(seed.join("models/seed-only.txt"), "seed-only\n").expect("seed only");
        fs::write(
            seed.join("wparse.local.toml"),
            "# seed overlay marker\n[admin_api]\nenabled = false\nbind = \"127.0.0.1:19090\"\n",
        )
        .expect("seed overlay");

        init_project(
            ProjectInitArgs {
                work_root: work.to_string_lossy().to_string(),
                repo: Some(fixture.remote_path.to_string_lossy().to_string()),
                version: Some("1.4.2".to_string()),
                seed: Some(seed.to_string_lossy().to_string()),
                ..Default::default()
            },
            &dict,
        )
        .await
        .expect("seed + remote init");

        assert_eq!(
            fs::read_to_string(work.join("models/version.txt")).expect("read version"),
            "1.4.2\n",
            "remote sync must overwrite seeded models"
        );
        assert!(
            !work.join("models/seed-only.txt").exists(),
            "remote sync must replace the whole seeded dir"
        );
        assert!(
            fs::read_to_string(work.join("wparse.local.toml"))
                .expect("read overlay")
                .contains("seed overlay marker"),
            "site-local overlay must survive remote sync"
        );
    }

    #[tokio::test]
    #[serial]
    async fn wpadm_project_init_seed_with_repo_overwrites_seeded_content() {
        let current_exe = std::env::current_exe().expect("current exe");
        let status = std::process::Command::new(current_exe)
            .env("WP_SEED_REMOTE_INIT_SUBPROCESS", "1")
            .arg("--exact")
            .arg("handlers::project::tests::seed_with_remote_subprocess_helper")
            .arg("--nocapture")
            .status()
            .expect("spawn subprocess");
        assert!(
            status.success(),
            "seed+remote init subprocess failed with status: {status}"
        );
    }

    #[tokio::test]
    async fn seed_with_remote_subprocess_helper() {
        if std::env::var_os("WP_SEED_REMOTE_INIT_SUBPROCESS").is_none() {
            return;
        }
        run_seed_with_remote_case().await;
    }

    #[tokio::test]
    #[serial]
    async fn wpadm_project_init_full_ok() {
        let work = uniq_tmp_dir();
        init_project(
            ProjectInitArgs {
                work_root: work.clone(),
                mode: Some("full".into()),
                repo: None,
                version: None,
                seed: None,
            },
            &orion_variate::EnvDict::test_default(),
        )
        .await
        .expect("project init");

        assert!(std::path::Path::new(&format!("{}/conf/wparse.toml", work)).exists());
        let wparse_conf = std::fs::read_to_string(format!("{}/conf/wparse.toml", work))
            .expect("read wparse.toml");
        assert!(!wparse_conf.contains("[admin_api]"));
        let local_conf = std::fs::read_to_string(format!("{}/wparse.local.toml", work))
            .expect("read local overlay");
        assert!(local_conf.contains("[admin_api]"));
        assert!(local_conf.contains("enabled = false"));
        assert!(
            local_conf.contains("${HOME}/.warp_parse/admin_api.token")
                || local_conf.contains("runtime/admin_api.token"),
            "local overlay should point at a usable token path"
        );
        assert!(std::path::Path::new(&format!("{}/conf/wpgen.toml", work)).exists());
        assert!(
            std::path::Path::new(&format!("{}/connectors/source.d/00-file_src.toml", work))
                .exists()
        );
    }

    #[tokio::test]
    #[serial]
    async fn wpadm_project_init_remote_defaults_to_latest_release() {
        let current_exe = std::env::current_exe().expect("current exe");
        let status = std::process::Command::new(current_exe)
            .env("WP_REMOTE_INIT_SUBPROCESS", "1")
            .arg("--exact")
            .arg("handlers::project::tests::remote_init_latest_release_subprocess_helper")
            .arg("--nocapture")
            .status()
            .expect("spawn subprocess");
        assert!(
            status.success(),
            "remote init subprocess failed with status: {}",
            status
        );
    }

    #[tokio::test]
    async fn remote_init_latest_release_subprocess_helper() {
        if std::env::var_os("WP_REMOTE_INIT_SUBPROCESS").is_none() {
            return;
        }
        run_remote_init_latest_release_case().await;
    }

    #[tokio::test]
    #[serial]
    async fn wpadm_project_init_remote_defaults_to_remote_head_when_release_tags_are_missing() {
        let current_exe = std::env::current_exe().expect("current exe");
        let status = std::process::Command::new(current_exe)
            .env("WP_REMOTE_INIT_SUBPROCESS", "1")
            .arg("--exact")
            .arg("handlers::project::tests::remote_init_without_release_tags_subprocess_helper")
            .arg("--nocapture")
            .status()
            .expect("spawn subprocess");
        assert!(
            status.success(),
            "remote init subprocess failed with status: {}",
            status
        );
    }

    #[tokio::test]
    async fn remote_init_without_release_tags_subprocess_helper() {
        if std::env::var_os("WP_REMOTE_INIT_SUBPROCESS").is_none() {
            return;
        }
        run_remote_init_without_release_tags_case().await;
    }
}
