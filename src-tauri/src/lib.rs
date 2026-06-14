pub mod commands;
pub mod models;
pub mod pipeline;
pub mod prefs;
pub mod queue;
pub mod settings;

use commands::AppState;
use queue::JobQueue;
use settings::OutputSettings;
use std::sync::Mutex;
use tauri::Manager;
use tauri_plugin_fs::FsExt;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            queue: Mutex::new(JobQueue::new()),
            settings: Mutex::new(OutputSettings::default()),
            lossless_write_even_if_larger: Mutex::new(false),
            job_semaphore: std::sync::Arc::new(tokio::sync::Semaphore::new(2)),
            cancel_flags: Mutex::new(std::collections::HashMap::new()),
        })
        .invoke_handler(tauri::generate_handler![
            commands::enqueue_paths,
            commands::cancel_job,
            commands::retry_job,
            commands::clear_completed,
            commands::snapshot_queue,
            commands::start_job,
            commands::start_all_pending,
            commands::get_output_settings,
            commands::set_output_settings,
            commands::get_lossless_prefs,
            commands::set_lossless_prefs,
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let handle = app.handle().clone();
            let loaded = prefs::load_output_settings(&handle).unwrap_or_else(|e| {
                log::warn!("failed to load output settings: {e}; using defaults");
                OutputSettings::default()
            });
            if let Some(ref dir) = loaded.fixed_directory {
                if let Err(e) = handle
                    .fs_scope()
                    .allow_directory(std::path::PathBuf::from(dir), true)
                {
                    log::warn!("fs_scope allow_directory for restored output path: {e}");
                }
            }
            {
                let state = handle.state::<AppState>();
                let mut g = state.settings.lock().map_err(|e| e.to_string())?;
                *g = loaded.clone();
            }
            commands::emit_settings_updated(&handle, &loaded)?;
            let lw = prefs::load_lossless_write_even_if_larger(&handle);
            {
                let state = handle.state::<AppState>();
                let mut g = state
                    .lossless_write_even_if_larger
                    .lock()
                    .map_err(|e| e.to_string())?;
                *g = lw;
            }
            commands::emit_lossless_prefs_updated(&handle, lw)?;
            // HEIC/HEIF 通过 libheif 挂到 image 解码管线（须在首次 decode 前调用一次）
            libheif_rs::integration::image::register_all_decoding_hooks();
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
