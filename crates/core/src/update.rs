//! Tells when a new version of spacetify is out.
//!
//! Once a day, the background service asks GitHub for the latest release of
//! spacetify (one small request to `api.github.com`, nothing about the
//! computer is sent) and shows a notification when it is newer than the
//! running version. The app reads the same answer to show a banner. Nothing
//! is downloaded: the notification and the banner open the release page,
//! where the user downloads the installer.
//!
//! What was found is kept in `<data>/service/update.json`, shared by the app
//! and the service, with the user's choice to turn the checks off.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::backup::write_atomic;
use crate::service::ServicePaths;

/// The version running now.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// GitHub's answer for the latest release. Drafts and pre-releases are left
/// out by GitHub itself.
const LATEST_API: &str = "https://api.github.com/repos/spacetify-mod/spacetify/releases/latest";
/// Where to download spacetify, when GitHub did not give the release's own page.
pub const RELEASES_PAGE: &str = "https://github.com/spacetify-mod/spacetify/releases/latest";
/// How long one answer is trusted by the service.
pub const DAILY: Duration = Duration::from_secs(24 * 60 * 60);
/// How long one answer is trusted when the app opens.
pub const APP_MAX_AGE: Duration = Duration::from_secs(6 * 60 * 60);
const TIMEOUT: Duration = Duration::from_secs(20);
const MAX_ANSWER: u64 = 1024 * 1024;

/// Contents of `update.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateState {
    /// The user turned the checks off.
    pub disabled: bool,
    /// When GitHub last answered, in seconds since 1970.
    pub checked_at: Option<u64>,
    /// The latest version GitHub gave, without the `v`.
    pub latest: Option<String>,
    /// The page of that release.
    pub url: Option<String>,
    /// The version a notification was already shown for.
    pub notified: Option<String>,
    /// The version whose banner the user closed in the app.
    pub dismissed: Option<String>,
}

impl UpdateState {
    /// The newer version to offer, if there is one.
    pub fn available(&self) -> Option<&str> {
        self.latest
            .as_deref()
            .filter(|latest| is_newer(CURRENT, latest))
    }

    /// The release page to open.
    pub fn page(&self) -> &str {
        self.url.as_deref().unwrap_or(RELEASES_PAGE)
    }

    /// True when the last answer is older than `max_age`, or there is none.
    pub fn is_due(&self, now: u64, max_age: Duration) -> bool {
        match self.checked_at {
            Some(at) => now.saturating_sub(at) >= max_age.as_secs() || at > now,
            None => true,
        }
    }
}

pub fn state_file(paths: &ServicePaths) -> PathBuf {
    paths.dir.join("update.json")
}

/// The saved state. A missing or damaged file gives the defaults.
pub fn load(paths: &ServicePaths) -> UpdateState {
    let path = state_file(paths);
    match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(err) if err.kind() == ErrorKind::NotFound => UpdateState::default(),
        Err(err) => {
            tracing::warn!("{}: {err}", path.display());
            UpdateState::default()
        }
    }
}

pub fn save(paths: &ServicePaths, state: &UpdateState) -> Result<()> {
    fs::create_dir_all(&paths.dir).map_err(crate::Error::io(&paths.dir))?;
    let json = serde_json::to_vec_pretty(state).expect("update state is serializable");
    write_atomic(&state_file(paths), &json)
}

/// Changes the saved state, keeping what the other program wrote meanwhile.
pub fn change(paths: &ServicePaths, edit: impl FnOnce(&mut UpdateState)) -> Result<UpdateState> {
    let mut state = load(paths);
    edit(&mut state);
    save(paths, &state)?;
    Ok(state)
}

/// Asks GitHub again if the last answer is older than `max_age` and the
/// checks are on. Returns the state, saved. A failed request keeps the last
/// answer, so it is retried next time.
pub fn check_if_due(paths: &ServicePaths, max_age: Duration) -> Result<UpdateState> {
    let state = load(paths);
    if state.disabled || !state.is_due(now(), max_age) {
        return Ok(state);
    }
    match fetch_latest() {
        Ok(release) => change(paths, |state| {
            state.checked_at = Some(now());
            match release {
                Some(release) => {
                    state.latest = Some(release.version);
                    state.url = Some(release.url);
                }
                // No release yet.
                None => {
                    state.latest = None;
                    state.url = None;
                }
            }
        }),
        Err(err) => {
            tracing::info!("could not look for a new version: {err}");
            Ok(state)
        }
    }
}

/// The latest release on GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Without the `v`.
    pub version: String,
    pub url: String,
}

/// Asks GitHub for the latest release. `None` when there is none yet.
pub fn fetch_latest() -> std::result::Result<Option<Release>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .user_agent(concat!("spacetify/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let mut response = match agent
        .get(LATEST_API)
        .header("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        Err(err) => return Err(err.to_string()),
    };
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_ANSWER)
        .read_to_vec()
        .map_err(|err| err.to_string())?;
    parse_release(&body).map(Some)
}

/// Reads GitHub's answer. Only the tag and the page are used.
pub fn parse_release(body: &[u8]) -> std::result::Result<Release, String> {
    #[derive(Deserialize)]
    struct Answer {
        tag_name: String,
        html_url: Option<String>,
    }
    let answer: Answer = serde_json::from_slice(body).map_err(|err| err.to_string())?;
    let version = answer.tag_name.trim().trim_start_matches('v').to_string();
    semver::Version::parse(&version).map_err(|err| format!("{}: {err}", answer.tag_name))?;
    // Only GitHub's own pages are opened.
    let url = answer
        .html_url
        .filter(|url| url.starts_with("https://github.com/spacetify-mod/spacetify/"))
        .unwrap_or_else(|| RELEASES_PAGE.to_string());
    Ok(Release { version, url })
}

/// True when `latest` is a later version than `current`.
pub fn is_newer(current: &str, latest: &str) -> bool {
    let parse = |text: &str| semver::Version::parse(text.trim().trim_start_matches('v')).ok();
    match (parse(current), parse(latest)) {
        (Some(current), Some(latest)) => latest > current,
        _ => false,
    }
}

/// Opens a web page in the default browser.
pub fn open_page(url: &str) {
    #[cfg(windows)]
    let mut command = {
        // explorer.exe hands a web address to the default browser, without
        // a console window.
        let mut command = std::process::Command::new("explorer.exe");
        command.arg(url);
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = std::process::Command::new("open");
        command.arg(url);
        command
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(url);
        command
    };
    if let Err(err) = command.spawn() {
        tracing::warn!("could not open {url}: {err}");
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.6.0", "0.6.1"));
        assert!(is_newer("0.6.0", "v0.7.0"));
        assert!(is_newer("0.9.9", "1.0.0"));
        assert!(!is_newer("0.6.0", "0.6.0"));
        assert!(!is_newer("0.6.1", "0.6.0"));
        // A pre-release is older than the version it leads to.
        assert!(!is_newer("0.7.0", "0.7.0-beta.1"));
        assert!(!is_newer("0.6.0", "not a version"));
    }

    #[test]
    fn reads_githubs_answer() {
        let body = br#"{"tag_name":"v0.7.0","html_url":"https://github.com/spacetify-mod/spacetify/releases/tag/v0.7.0","name":"x"}"#;
        assert_eq!(
            parse_release(body).unwrap(),
            Release {
                version: "0.7.0".into(),
                url: "https://github.com/spacetify-mod/spacetify/releases/tag/v0.7.0".into(),
            }
        );
        // A page elsewhere is never opened.
        let body = br#"{"tag_name":"v0.7.0","html_url":"https://evil.example/"}"#;
        assert_eq!(parse_release(body).unwrap().url, RELEASES_PAGE);
        assert!(parse_release(br#"{"tag_name":"latest"}"#).is_err());
    }

    #[test]
    fn asks_again_only_when_due() {
        let mut state = UpdateState::default();
        assert!(state.is_due(1000, DAILY));
        state.checked_at = Some(1000);
        assert!(!state.is_due(1000 + 60, DAILY));
        assert!(state.is_due(1000 + DAILY.as_secs(), DAILY));
        // The clock went back: ask again rather than wait.
        assert!(state.is_due(10, DAILY));
    }

    #[test]
    fn offers_only_newer_versions() {
        let mut state = UpdateState {
            latest: Some("0.0.1".into()),
            ..UpdateState::default()
        };
        assert_eq!(state.available(), None);
        state.latest = Some("999.0.0".into());
        assert_eq!(state.available(), Some("999.0.0"));
        assert_eq!(state.page(), RELEASES_PAGE);
    }

    #[test]
    fn keeps_the_state_and_survives_a_damaged_file() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ServicePaths {
            dir: dir.path().join("service"),
        };
        assert_eq!(load(&paths), UpdateState::default());
        let saved = change(&paths, |state| {
            state.disabled = true;
            state.dismissed = Some("0.7.0".into());
        })
        .unwrap();
        assert_eq!(load(&paths), saved);
        // Turned off: no request at all.
        assert_eq!(check_if_due(&paths, Duration::ZERO).unwrap(), saved);
        fs::write(state_file(&paths), b"{not json").unwrap();
        assert_eq!(load(&paths), UpdateState::default());
    }
}
