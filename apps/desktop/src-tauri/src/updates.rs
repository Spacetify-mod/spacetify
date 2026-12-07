//! A new version of spacetify: the banner of the window and its switch in
//! Settings. The background service looks once a day and shows the
//! notification; the window asks again when it opens, if the last answer is
//! a few hours old. Both share `<data>/service/update.json`
//! (see `spacetify_core::update`).

use serde::Serialize;
use spacetify_core::update::{self, UpdateState};
use tauri::State;

use crate::commands::{Answer, blocking, fail};
use crate::state::Shared;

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
