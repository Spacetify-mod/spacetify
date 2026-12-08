//! spacetify desktop app: a window and a tray icon on top of
//! `spacetify_core`, like the CLI. It holds no mod logic of its own.

mod commands;
mod leave;
mod model;
mod state;
mod submit;
mod terminal;
mod tray;
mod updates;

use std::sync::PoisonError;

use tauri::{Emitter, Manager, RunEvent, WindowEvent};

pub fn run() {
    spacetify_core::logs::init(0);
    let state = state::AppState::load();
    let lang = state.lang();
    let args: Vec<String> = std::env::args().collect();
    let start_page = submit::StartPage(std::sync::Mutex::new(submit::StartPage::from_args(&args)));

    let built = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            tray::show_main(app);
            // Started again for a page (the gallery's "Submit a mod"): the
            // window already open goes there.
            if let Some(page) = submit::StartPage::from_args(&args) {
                let _ = app.emit("open-page", page);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .manage(start_page)
        .setup(move |app| {
            tray::create(app.handle(), lang)?;
            // The gallery inside Spotify needs the service: opening the app
            // starts it, unless the user stopped it themselves.
            let state = app.state::<state::Shared>().inner().clone();
            std::thread::spawn(move || commands::start_service_if_wanted(&state));
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window keeps the app in the notification area.
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.label() == "main"
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::overview,
            commands::apply,
            commands::restore,
            commands::launch_spotify,
            commands::list_mods,
            commands::install_mod,
            commands::install_example,
            commands::uninstall_mod,
            commands::set_theme,
            commands::set_extension,
            commands::set_setting,
            commands::doctor,
            commands::repair_info,
            commands::set_service_running,
            commands::set_autostart,
            commands::service_check,
            commands::get_settings,
            commands::set_language,
            leave::spicetify_plan,
            leave::leave_spicetify,
            submit::take_start_page,
            submit::submit_candidates,
            submit::submit_review,
            submit::submit_prepare,
            terminal::run_cli,
            terminal::stop_cli,
            updates::update_status,
            updates::set_update_checks,
            updates::dismiss_update,
            updates::install_update,
        ])
        .build(tauri::generate_context!());

    match built {
        Ok(app) => app.run(|app, event| {
            // A command started from the Terminal tab ends with the app.
            if let RunEvent::Exit = event
                && let Some(state) = app.try_state::<state::Shared>()
                && let Some(child) = state
                    .terminal
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .as_mut()
            {
                let _ = child.kill();
            }
        }),
        Err(err) => {
            tracing::error!("could not start the window: {err}");
            std::process::exit(1);
        }
    }
}
