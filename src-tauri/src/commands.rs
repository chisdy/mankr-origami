use crate::models::{Job, JobId, JobKind, JobOptions};
use crate::queue::JobQueue;
use serde::Deserialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};

pub struct AppState {
    pub queue: Mutex<JobQueue>,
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
    app
        .emit("queue-updated", jobs)
        .map_err(|e| format!("emit queue-updated: {e}"))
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
