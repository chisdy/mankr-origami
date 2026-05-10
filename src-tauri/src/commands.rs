use crate::models::{Job, JobId, JobKind, JobOptions};
use crate::queue::JobQueue;
use crate::settings::{OutputMode, OutputSettings, OutputSettingsSnapshot};
use serde::Deserialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_fs::FsExt;

pub struct AppState {
    pub queue: Mutex<JobQueue>,
    pub settings: Mutex<OutputSettings>,
}

/// 与前端 `invoke('enqueue_paths', { payload })` 对齐
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueuePayload {
    pub paths: Vec<String>,
    pub kind: JobKind,
    #[serde(default)]
    pub options: JobOptions,
}

fn emit_queue_updated(app: &AppHandle, queue: &JobQueue) -> Result<(), String> {
    let jobs: Vec<Job> = queue.jobs().to_vec();
    app.emit("queue-updated", jobs)
        .map_err(|e| format!("emit queue-updated: {e}"))
}

fn emit_settings_updated(app: &AppHandle, settings: &OutputSettings) -> Result<(), String> {
    let snap = OutputSettingsSnapshot::from(settings);
    app.emit("settings-updated", snap)
        .map_err(|e| format!("emit settings-updated: {e}"))
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetOutputPayload {
    pub mode: OutputMode,
    pub fixed_directory: Option<String>,
}

#[tauri::command]
pub fn get_output_settings(state: State<AppState>) -> Result<OutputSettingsSnapshot, String> {
    let settings = state.settings.lock().map_err(|e| e.to_string())?;
    Ok(OutputSettingsSnapshot::from(&*settings))
}

#[tauri::command]
pub fn set_output_settings(
    app: AppHandle,
    state: State<AppState>,
    payload: SetOutputPayload,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    match payload.mode {
        OutputMode::AlongsideSource => {
            settings.mode = OutputMode::AlongsideSource;
            settings.fixed_directory = None;
        }
        OutputMode::FixedDirectory => {
            settings.mode = OutputMode::FixedDirectory;
            let dir = payload.fixed_directory.and_then(|s| {
                let t = s.trim();
                if t.is_empty() {
                    None
                } else {
                    Some(t.to_string())
                }
            });
            if let Some(ref path) = dir {
                app.fs_scope()
                    .allow_directory(std::path::PathBuf::from(path), true)
                    .map_err(|e| e.to_string())?;
            }
            settings.fixed_directory = dir;
        }
    }
    emit_settings_updated(&app, &settings)?;
    Ok(())
}

#[tauri::command]
pub fn enqueue_paths(
    app: AppHandle,
    state: State<AppState>,
    payload: EnqueuePayload,
) -> Result<Vec<String>, String> {
    let mut q = state.queue.lock().map_err(|e| e.to_string())?;
    let mut ids = Vec::with_capacity(payload.paths.len());
    for path in payload.paths {
        let id = q.enqueue(path, payload.kind, payload.options.clone());
        ids.push(id.0);
    }
    emit_queue_updated(&app, &q)?;
    Ok(ids)
}

#[tauri::command]
pub fn cancel_job(app: AppHandle, state: State<AppState>, id: String) -> Result<(), String> {
    let mut q = state.queue.lock().map_err(|e| e.to_string())?;
    q.cancel(&JobId(id)).map_err(|e| e.to_string())?;
    emit_queue_updated(&app, &q)
}

#[tauri::command]
pub fn retry_job(app: AppHandle, state: State<AppState>, id: String) -> Result<(), String> {
    let mut q = state.queue.lock().map_err(|e| e.to_string())?;
    q.retry(&JobId(id)).map_err(|e| e.to_string())?;
    emit_queue_updated(&app, &q)
}

#[tauri::command]
pub fn clear_completed(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let mut q = state.queue.lock().map_err(|e| e.to_string())?;
    q.clear_completed();
    emit_queue_updated(&app, &q)
}

#[tauri::command]
pub fn snapshot_queue(state: State<AppState>) -> Result<Vec<Job>, String> {
    let q = state.queue.lock().map_err(|e| e.to_string())?;
    Ok(q.jobs().to_vec())
}

/// 开发调试用：将任务标为运行中（后续由真实管线替换）
#[tauri::command]
pub fn dev_start_job(app: AppHandle, state: State<AppState>, id: String) -> Result<(), String> {
    let mut q = state.queue.lock().map_err(|e| e.to_string())?;
    q.start(&JobId(id)).map_err(|e| e.to_string())?;
    emit_queue_updated(&app, &q)
}
