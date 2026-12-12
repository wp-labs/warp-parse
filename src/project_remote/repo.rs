use std::fs;
use std::path::Path;

use crate::compat::UvsFrom;
use git2::build::RepoBuilder;
use git2::{
    Cred, CredentialType, ErrorCode, FetchOptions, Oid, Remote, RemoteCallbacks, Repository,
    ResetType,
};
use orion_error::conversion::ToStructError;
use semver::Version;
use wp_error::run_error::RunResult;
use wp_error::RunReason;

use super::managed::remove_path;
use super::{
    conf_err_source, requested_version_not_found_err, state_path, validate_credentials, RemoteAuth,
    RemoteGroup, ResolvedTag, STATE_FILE,
};

pub(super) fn prepare_remote_repo(
    remote_root: &Path,
    repo_url: &str,
    auth: Option<&RemoteAuth>,
) -> RunResult<Repository> {
    let (repo_url, auth) = resolve_url_and_auth(repo_url, auth)?;
    let repo_url = repo_url.as_str();
    let auth = auth.as_ref();

    if !remote_root.exists() {
        if let Some(parent) = remote_root.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| conf_err_source(format!("create {} failed", parent.display()), e))?;
        }
        return clone_repo(repo_url, remote_root, auth);
    }

    match Repository::open(remote_root) {
        Ok(repo) => {
            ensure_remote(&repo, repo_url)?;
            Ok(repo)
        }
        Err(err) if err.code() == ErrorCode::NotFound => {
            remove_path(remote_root)?;
            clone_repo(repo_url, remote_root, auth)
        }
        Err(err) => Err(conf_err_source(
            format!(
                "open remote cache repository {} failed",
                remote_root.display()
            ),
            err,
        )),
    }
}

fn clone_repo(
    repo_url: &str,
    remote_root: &Path,
    auth: Option<&RemoteAuth>,
) -> RunResult<Repository> {
    let mut builder = RepoBuilder::new();
    if let Some(auth) = auth {
        let mut fetch_options = FetchOptions::new();
        fetch_options.remote_callbacks(credential_callbacks(auth));
        builder.fetch_options(fetch_options);
    }
    builder.clone(repo_url, remote_root).map_err(|e| {
        conf_err_source(
            format!(
                "clone remote repository {} into {} failed{}",
                repo_url,
                remote_root.display(),
                remote_auth_hint(&e)
            ),
            e,
        )
    })
}

pub(super) fn fetch_remote_tags(
    repo: &Repository,
    repo_url: &str,
    auth: Option<&RemoteAuth>,
) -> RunResult<()> {
    let (repo_url, auth) = resolve_url_and_auth(repo_url, auth)?;
    let repo_url = repo_url.as_str();
    clear_local_release_tags(repo)?;
    let mut remote = ensure_remote(repo, repo_url)?;
    let mut fetch_options = FetchOptions::new();
    fetch_options.prune(git2::FetchPrune::On);
    if let Some(auth) = auth.as_ref() {
        fetch_options.remote_callbacks(credential_callbacks(auth));
    }
    remote
        .fetch(
            &[
                "+HEAD:refs/remotes/origin/HEAD",
                "+refs/heads/*:refs/remotes/origin/*",
                "+refs/tags/*:refs/tags/*",
            ],
            Some(&mut fetch_options),
            None,
        )
        .map_err(|e| {
            conf_err_source(
                format!("fetch remote tags failed{}", remote_auth_hint(&e)),
                e,
            )
        })?;
    Ok(())
}

fn remote_auth_hint(err: &git2::Error) -> &'static str {
    if err.code() == ErrorCode::Auth {
        " (authentication failed; check project_remote.username/password or token)"
    } else {
        ""
    }
}

fn credential_callbacks(auth: &RemoteAuth) -> RemoteCallbacks<'static> {
    let username = auth.username().to_string();
    let password = auth.password().to_string();
    let mut callbacks = RemoteCallbacks::new();
    callbacks.credentials(move |_url, username_from_url, allowed_types| {
        if allowed_types.contains(CredentialType::USER_PASS_PLAINTEXT) {
            Cred::userpass_plaintext(&username, &password)
        } else if allowed_types.contains(CredentialType::USERNAME) {
            Cred::username(&username)
        } else if allowed_types.contains(CredentialType::SSH_KEY) {
            // Keep SSH remotes working: using the configured user name (or the
            // one embedded in the URL) lets libgit2 fall back to the agent.
            Cred::ssh_key_from_agent(username_from_url.unwrap_or(&username))
        } else {
            Cred::default()
        }
    });
    callbacks
}

/// Remove credentials embedded in an HTTP(S) URL.
///
/// Returns the sanitized URL plus the extracted user name / password. Local
/// paths and URLs without a user-info section pass through unchanged.
pub(super) fn split_url_credentials(repo_url: &str) -> (String, Option<RemoteAuth>) {
    let Some(authority_start) = http_authority_start(repo_url) else {
        // SSH remotes legitimately carry `user@host`; never touch them here.
        return (repo_url.to_string(), None);
    };
    let Some(userinfo_end) = url_userinfo_end(repo_url, authority_start) else {
        return (repo_url.to_string(), None);
    };
    let userinfo = &repo_url[authority_start..userinfo_end];
    let host_and_rest = &repo_url[userinfo_end + 1..];
    let (username, password) = match userinfo.split_once(':') {
        Some((user, pass)) => (user.to_string(), pass.to_string()),
        None => (userinfo.to_string(), String::new()),
    };
    let clean = format!("{}{}", &repo_url[..authority_start], host_and_rest);
    (clean, Some(RemoteAuth::new(username, password)))
}

/// Replace the user-info section of an HTTP(S) URL with `***` for logging and
/// error messages.
pub(super) fn redact_repo_url(repo_url: &str) -> String {
    let Some(authority_start) = http_authority_start(repo_url) else {
        return repo_url.to_string();
    };
    let Some(userinfo_end) = url_userinfo_end(repo_url, authority_start) else {
        return repo_url.to_string();
    };
    format!(
        "{}***{}",
        &repo_url[..authority_start],
        &repo_url[userinfo_end..]
    )
}

/// Start of the authority section for HTTP(S) URLs only.
fn http_authority_start(repo_url: &str) -> Option<usize> {
    if repo_url
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"))
    {
        Some(8)
    } else if repo_url
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("http://"))
    {
        Some(7)
    } else {
        None
    }
}

/// Byte offset of the `@` that terminates the user-info section, if any.
fn url_userinfo_end(repo_url: &str, authority_start: usize) -> Option<usize> {
    let rest = &repo_url[authority_start..];
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let at = authority.rfind('@')?;
    Some(authority_start + at)
}

fn resolve_url_and_auth(
    repo_url: &str,
    auth: Option<&RemoteAuth>,
) -> RunResult<(String, Option<RemoteAuth>)> {
    let (clean, embedded) = split_url_credentials(repo_url);
    let effective = auth
        .cloned()
        .filter(|auth| !auth.is_empty())
        .or_else(|| embedded.filter(|auth| !auth.is_empty()));
    if let Some(auth) = effective.as_ref() {
        validate_credentials(auth.username(), auth.password())?;
    }
    Ok((clean, effective))
}

fn clear_local_release_tags(repo: &Repository) -> RunResult<()> {
    let refs = repo
        .references_glob("refs/tags/*")
        .map_err(|e| conf_err_source("list local tags failed", e))?;
    for reference in refs {
        let mut reference = reference.map_err(|e| conf_err_source("read local tag failed", e))?;
        let Ok(name) = reference.name() else {
            continue;
        };
        let Some(tag) = name.strip_prefix("refs/tags/") else {
            continue;
        };
        if parse_tag_version(tag).is_none() {
            continue;
        }
        reference
            .delete()
            .map_err(|e| conf_err_source("delete local tag failed", e))?;
    }
    Ok(())
}

fn ensure_remote<'a>(repo: &'a Repository, repo_url: &str) -> RunResult<Remote<'a>> {
    match repo.find_remote("origin") {
        Ok(remote) => {
            if remote.url().ok() != Some(repo_url) {
                repo.remote_set_url("origin", repo_url)
                    .map_err(|e| conf_err_source("set origin URL failed", e))?;
            }
            repo.find_remote("origin")
                .map_err(|e| conf_err_source("find origin remote failed", e))
        }
        Err(_) => repo
            .remote("origin", repo_url)
            .map_err(|e| conf_err_source("create origin remote failed", e)),
    }
}

pub(super) fn resolve_default_target(
    work_root: &Path,
    repo: &Repository,
    init_version: Option<&str>,
    group: Option<RemoteGroup>,
) -> RunResult<ResolvedTag> {
    if is_first_initialization(work_root, group)? {
        if let Some(init_version) = init_version {
            if !init_version.trim().is_empty() {
                return resolve_tag_for_version(repo, init_version.trim())?
                    .ok_or_else(|| requested_version_not_found_err(init_version.trim()));
            }
        }
    }
    match resolve_latest_released_target(repo)? {
        Some(resolved) => Ok(resolved),
        None => resolve_remote_head_target(repo),
    }
}

fn is_first_initialization(work_root: &Path, group: Option<RemoteGroup>) -> RunResult<bool> {
    match group {
        Some(g) => {
            let state = super::state::load_state(work_root)?;
            let has_group = match state {
                Some(super::ProjectRemoteState::Dual { models, infra }) => match g {
                    RemoteGroup::Models => models.is_some(),
                    RemoteGroup::Infra => infra.is_some(),
                },
                _ => false,
            };
            Ok(!has_group)
        }
        None => Ok(!state_path(work_root, STATE_FILE)?.exists()),
    }
}

fn resolve_latest_released_target(repo: &Repository) -> RunResult<Option<ResolvedTag>> {
    let names = repo
        .tag_names(None)
        .map_err(|e| conf_err_source("list tags failed", e))?;
    let latest = names
        .iter()
        .flatten()
        .flatten()
        .filter_map(parse_tag_version)
        .max_by(|a, b| a.1.cmp(&b.1))
        .map(|(version, _)| version);
    match latest {
        Some(version) => resolve_tag_for_version(repo, &version),
        None => Ok(None),
    }
}

fn resolve_remote_head_target(repo: &Repository) -> RunResult<ResolvedTag> {
    let head = repo
        .find_reference("refs/remotes/origin/HEAD")
        .map_err(|e| conf_err_source("resolve origin HEAD failed", e))?;
    let target_name = head
        .symbolic_target()
        .map_err(|_| origin_head_not_symbolic_err())?
        .ok_or_else(origin_head_not_symbolic_err)?;
    let branch = target_name
        .strip_prefix("refs/remotes/origin/")
        .unwrap_or(target_name)
        .to_string();
    let commit = repo
        .find_reference(target_name)
        .and_then(|reference| reference.peel_to_commit())
        .map_err(|e| {
            conf_err_source(
                format!("resolve origin HEAD target {} failed", target_name),
                e,
            )
        })?;
    Ok(ResolvedTag {
        tag: format!("HEAD@{}", branch),
        version: branch,
        commit_id: commit.id(),
    })
}

pub(super) fn resolve_tag_for_version(
    repo: &Repository,
    version: &str,
) -> RunResult<Option<ResolvedTag>> {
    let names = repo
        .tag_names(None)
        .map_err(|e| conf_err_source("list tags failed", e))?;
    for name in names.iter().flatten().flatten() {
        let Some((normalized, _)) = parse_tag_version(name) else {
            continue;
        };
        if normalized != version {
            continue;
        }
        let obj = repo
            .revparse_single(&format!("refs/tags/{}", name))
            .map_err(|e| conf_err_source(format!("resolve tag {} failed", name), e))?;
        let commit = obj
            .peel_to_commit()
            .map_err(|e| conf_err_source(format!("peel tag {} to commit failed", name), e))?;
        return Ok(Some(ResolvedTag {
            tag: name.to_string(),
            version: normalized,
            commit_id: commit.id(),
        }));
    }
    Ok(None)
}

fn parse_tag_version(tag: &str) -> Option<(String, Version)> {
    let trimmed = tag.strip_prefix('v').unwrap_or(tag);
    Version::parse(trimmed)
        .ok()
        .map(|version| (trimmed.to_string(), version))
}

fn origin_head_not_symbolic_err() -> wp_error::RunError {
    RunReason::from_logic()
        .to_err()
        .with_detail("origin HEAD is not a symbolic ref")
}

pub(super) fn checkout_commit(repo: &Repository, commit_id: Oid, tag: &str) -> RunResult<()> {
    let commit = repo
        .find_commit(commit_id)
        .map_err(|e| conf_err_source(format!("load target commit {} failed", commit_id), e))?;
    repo.set_head_detached(commit_id)
        .map_err(|e| conf_err_source("set detached HEAD failed", e))?;
    // Use a hard reset instead of `checkout_tree(force)`: it also restores
    // tracked files that disappeared from the cache working tree, which would
    // otherwise be copied as missing into the project during sync.
    repo.reset(commit.as_object(), ResetType::Hard, None)
        .map_err(|e| conf_err_source(format!("checkout tag {} failed", tag), e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_url_credentials_extracts_and_strips_userinfo() {
        let (url, auth) =
            split_url_credentials("https://git-user:s3cret-token@git.example.com/acme/repo.git");
        assert_eq!(url, "https://git.example.com/acme/repo.git");
        let auth = auth.expect("embedded auth");
        assert_eq!(auth.username(), "git-user");
        assert_eq!(auth.password(), "s3cret-token");
    }

    #[test]
    fn plain_urls_local_paths_and_ssh_urls_pass_through() {
        for url in [
            "https://git.example.com/acme/repo.git",
            "/tmp/local/repo",
            "file:///tmp/repo",
            "ssh://git@github.com/acme/repo.git",
            "git@github.com:acme/repo.git",
        ] {
            let (clean, auth) = split_url_credentials(url);
            assert_eq!(clean, url);
            assert!(auth.is_none(), "unexpected auth for {url}");
        }
    }

    #[test]
    fn split_url_credentials_handles_http_port_and_username_only() {
        let (url, auth) = split_url_credentials("http://git-user@git.example.com:3000/repo.git");
        assert_eq!(url, "http://git.example.com:3000/repo.git");
        let auth = auth.expect("auth");
        assert_eq!(auth.username(), "git-user");
        assert_eq!(auth.password(), "");

        let (url, auth) = split_url_credentials("https://user:pa@ss@git.example.com/repo.git");
        assert_eq!(url, "https://git.example.com/repo.git");
        let auth = auth.expect("auth");
        assert_eq!(auth.username(), "user");
        assert_eq!(auth.password(), "pa@ss");
    }

    #[test]
    fn redact_repo_url_hides_userinfo() {
        let redacted =
            redact_repo_url("https://git-user:s3cret-token@git.example.com/acme/repo.git");
        assert_eq!(redacted, "https://***@git.example.com/acme/repo.git");
        assert!(!redacted.contains("s3cret-token"));
        assert!(!redacted.contains("git-user"));

        assert_eq!(
            redact_repo_url("http://user:token@host:3000/repo.git"),
            "http://***@host:3000/repo.git"
        );
        assert_eq!(
            redact_repo_url("https://git.example.com/repo.git"),
            "https://git.example.com/repo.git"
        );
        assert_eq!(
            redact_repo_url("ssh://git@github.com/acme/repo.git"),
            "ssh://git@github.com/acme/repo.git"
        );
    }

    #[test]
    fn configured_credentials_take_precedence_over_embedded() {
        let configured = RemoteAuth::new("config-user", "config-token");
        let (url, auth) = resolve_url_and_auth(
            "https://embedded-user:embedded-token@git.example.com/repo.git",
            Some(&configured),
        )
        .expect("resolve");
        assert_eq!(url, "https://git.example.com/repo.git");
        let auth = auth.expect("auth");
        assert_eq!(auth.username(), "config-user");
        assert_eq!(auth.password(), "config-token");
    }

    #[test]
    fn empty_config_auth_falls_back_to_embedded_credentials() {
        let empty = RemoteAuth::new("", "");
        let (url, auth) = resolve_url_and_auth(
            "https://embedded-user:embedded-token@git.example.com/repo.git",
            Some(&empty),
        )
        .expect("resolve");
        assert_eq!(url, "https://git.example.com/repo.git");
        let auth = auth.expect("embedded auth");
        assert_eq!(auth.username(), "embedded-user");
        assert_eq!(auth.password(), "embedded-token");
    }

    #[test]
    fn empty_embedded_userinfo_is_treated_as_no_auth() {
        let (url, auth) =
            resolve_url_and_auth("https://@git.example.com/repo.git", None).expect("resolve");
        assert_eq!(url, "https://git.example.com/repo.git");
        assert!(auth.is_none());
    }

    #[test]
    fn no_configured_credentials_keeps_public_url_unchanged() {
        let (url, auth) =
            resolve_url_and_auth("https://git.example.com/repo.git", None).expect("resolve");
        assert_eq!(url, "https://git.example.com/repo.git");
        assert!(auth.is_none());
    }

    #[test]
    fn unresolved_embedded_credentials_are_rejected() {
        let err = resolve_url_and_auth(
            "https://user:${SEC_MISSING_TOKEN}@git.example.com/repo.git",
            None,
        )
        .expect_err("missing embedded token must fail");
        assert!(
            err.to_string().contains("SEC_MISSING_TOKEN"),
            "error must name the variable: {err}"
        );
    }

    #[test]
    fn origin_url_is_stored_without_credentials() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repository::init(dir.path()).expect("init repo");
        let (clean, auth) = resolve_url_and_auth(
            "https://git-user:s3cret-token@git.example.com/acme/repo.git",
            None,
        )
        .expect("resolve");
        assert!(auth.is_some());
        drop(ensure_remote(&repo, &clean).expect("ensure origin remote"));

        let config =
            std::fs::read_to_string(dir.path().join(".git/config")).expect("read .git/config");
        assert!(
            config.contains("https://git.example.com/acme/repo.git"),
            "origin URL should be stored clean: {config}"
        );
        assert!(
            !config.contains("s3cret-token"),
            "config leaked token: {config}"
        );
        assert!(!config.contains("git-user"), "config leaked user: {config}");
    }
}
