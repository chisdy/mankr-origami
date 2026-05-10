pub mod commands;
pub mod models;
pub mod queue;

use commands::AppState;
use queue::JobQueue;
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .manage(AppState {
      queue: Mutex::new(JobQueue::new()),
    })
    .invoke_handler(tauri::generate_handler![
      commands::enqueue_paths,
      commands::cancel_job,
      commands::retry_job,
      commands::clear_completed,
      commands::snapshot_queue,
      commands::dev_start_job,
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
