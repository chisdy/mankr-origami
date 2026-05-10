pub mod commands;
pub mod models;
pub mod queue;
pub mod settings;

use commands::AppState;
use queue::JobQueue;
use settings::OutputSettings;
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            queue: Mutex::new(JobQueue::new()),
            settings: Mutex::new(OutputSettings::default()),
        })
        .invoke_handler(tauri::generate_handler![
            commands::enqueue_paths,
            commands::cancel_job,
            commands::retry_job,
            commands::clear_completed,
            commands::snapshot_queue,
            commands::dev_start_job,
            commands::get_output_settings,
            commands::set_output_settings,
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
