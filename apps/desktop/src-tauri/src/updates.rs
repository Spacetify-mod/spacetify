//! A new version of spacetify: the banner of the window and its switch in
//! Settings. The background service looks once a day and shows the
//! notification; the window asks again when it opens, if the last answer is
//! a few hours old. Both share `<data>/service/update.json`
//! (see `spacetify_core::update`).
//!
//! On Windows, when the app runs from the installed folder, *Update*
//! downloads the new installer, checks it and runs it with `--update`: the
//! installer closes the app, puts the new version in place and opens it
//! again. Elsewhere, *Download* opens the release page.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::Serialize;
use spacetify_core::update::{self, UpdateState};
use spacetify_core::{Lang, tr};
use tauri::{AppHandle, Emitter, State};

use crate::commands::{Answer, blocking, fail};
use crate::state::{Failure, Shared};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateView {
    pub current: &'static str,
    /// The newer version, if there is one.
    pub available: Option<String>,
    /// Its download page.
    pub url: String,
    /// The user closed the banner for this version.
    pub dismissed: bool,
    pub enabled: bool,
    /// When GitHub last answered, in seconds since 1970.
    pub checked_at: Option<u64>,
    /// The app can update itself (Windows, installed copy).
    pub installable: bool,
}

/// Where the download stands, for the window.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub received: u64,
    pub total: Option<u64>,
}

/// The folder of the running app, when it is the copy the installer put in
/// place (its `uninstall.exe` lies next to it). A copy run from elsewhere
/// (a build, a portable copy) is not replaced by the installer.
fn installed_dir() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join("uninstall.exe")
        .is_file()
        .then(|| dir.to_path_buf())
}

fn view(state: &UpdateState) -> UpdateView {
    let available = state.available().map(str::to_string);
    UpdateView {
        current: update::CURRENT,
        dismissed: available.is_some() && state.dismissed == available,
        available,
        url: state.page().to_string(),
        enabled: !state.disabled,
        checked_at: state.checked_at,
        installable: installed_dir().is_some(),
    }
}

/// `now`: ask GitHub at once (the "Check now" button), else only if the last
/// answer is a few hours old.
#[tauri::command]
pub async fn update_status(state: State<'_, Shared>, now: bool) -> Answer<UpdateView> {
    let state = state.inner().clone();
    blocking(move || {
        let lang = state.lang();
        let max_age = if now {
            std::time::Duration::ZERO
        } else {
            update::APP_MAX_AGE
        };
        let found = update::check_if_due(&state.service, max_age).map_err(fail(lang))?;
        Ok(view(&found))
    })
    .await
}

#[tauri::command]
pub async fn set_update_checks(state: State<'_, Shared>, enabled: bool) -> Answer<UpdateView> {
    let state = state.inner().clone();
    blocking(move || {
        let lang = state.lang();
        let saved = update::change(&state.service, |update| update.disabled = !enabled)
            .map_err(fail(lang))?;
        Ok(view(&saved))
    })
    .await
}

/// Hides the banner until a later version comes out.
#[tauri::command]
pub async fn dismiss_update(state: State<'_, Shared>, version: String) -> Answer<UpdateView> {
    let state = state.inner().clone();
    blocking(move || {
        let lang = state.lang();
        let saved = update::change(&state.service, |update| update.dismissed = Some(version))
            .map_err(fail(lang))?;
        Ok(view(&saved))
    })
    .await
}

/// Downloads the new version's installer, checks it and runs it. The
/// installer closes this app; on success this returns just before.
#[tauri::command]
pub async fn install_update(app: AppHandle, state: State<'_, Shared>) -> Answer<()> {
    let state = state.inner().clone();
    blocking(move || {
        let lang = state.lang();
        if installed_dir().is_none() {
            return Err(Failure::new(
                None,
                tr!(
                    lang,
                    "This copy of spacetify cannot update itself. Download the new version from GitHub.",
                    "Cette copie de spacetify ne peut pas se mettre à jour toute seule. Télécharge la nouvelle version sur GitHub."
                ),
            ));
        }
        let found = update::check_if_due(&state.service, Duration::ZERO).map_err(fail(lang))?;
        let Some(version) = found.available().map(str::to_string) else {
            return Err(Failure::new(
                None,
                tr!(lang, "You already have the latest version.", "Tu as déjà la dernière version."),
            ));
        };
        let dir = std::env::temp_dir().join("spacetify-update");
        // Installers of earlier updates.
        let _ = std::fs::remove_dir_all(&dir);
        let mut last = Instant::now() - Duration::from_secs(1);
        let installer = update::download_installer(&version, &dir, |received, total| {
            let done = total.is_some_and(|total| received >= total);
            if done || last.elapsed() >= Duration::from_millis(100) {
                last = Instant::now();
                let _ = app.emit("update-progress", DownloadProgress { received, total });
            }
        })
        .map_err(|err| download_failed(lang, &err))?;
        std::process::Command::new(&installer)
            .arg("--update")
            .spawn()
            .map_err(|err| download_failed(lang, &err.to_string()))?;
        Ok(())
    })
    .await
}

fn download_failed(lang: Lang, err: &str) -> Failure {
    tracing::warn!("update: {err}");
    Failure::new(
        None,
        tr!(
            lang,
            "The update could not be downloaded or checked ({err}). Nothing was changed: try again later, or download it from GitHub.",
            "La mise à jour n'a pas pu être téléchargée ou vérifiée ({err}). Rien n'a été changé : réessaie plus tard, ou télécharge-la sur GitHub."
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_banner_stays_closed_for_that_version_only() {
        let mut state = UpdateState {
            latest: Some("999.0.0".into()),
            dismissed: Some("998.0.0".into()),
            ..UpdateState::default()
        };
        let shown = view(&state);
        assert_eq!(shown.available.as_deref(), Some("999.0.0"));
        assert!(!shown.dismissed);
        assert!(shown.enabled);
        state.dismissed = Some("999.0.0".into());
        assert!(view(&state).dismissed);
        state.latest = Some("0.0.1".into());
        assert_eq!(view(&state).available, None);
        assert!(!view(&state).dismissed);
    }
}
