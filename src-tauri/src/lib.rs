mod commands;

use std::sync::Arc;

use duuper_core::paths::Home;
use duuper_core::service::move_to_trash;
use duuper_core::Duuper;
use tauri::Manager;

pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            app.manage(Arc::new(Duuper::new(Home::resolve()?, move_to_trash)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_get_version,
            commands::apps_list,
            commands::profiles_list,
            commands::profiles_create,
            commands::profiles_update,
            commands::profiles_launch,
            commands::profiles_stop,
            commands::profiles_delete,
            commands::profiles_size,
            commands::profiles_open_folder,
            commands::settings_get,
            commands::settings_acknowledge_tos,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("Duuper could not start: {error}");
        std::process::exit(1);
    }
}
