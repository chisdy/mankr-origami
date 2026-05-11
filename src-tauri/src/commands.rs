use crate::models::{Job, JobId, JobKind, JobOptions, JobStatus};
use crate::pipeline::paths::{
    convert_target_format_label, format_label_for_path, lossless_target_format_label,
};
use crate::pipeline::{plan_output_path, process_file};
use crate::prefs;
use crate::queue::JobQueue;
use crate::settings::{OutputMode, OutputSettings, OutputSettingsSnapshot};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_fs::FsExt;
use tokio::sync::Semaphore;

pub struct AppState {
    pub queue: Mutex<JobQueue>,
    pub settings: Mutex<OutputSettings>,
    /// 与 `prefs::load_lossless_write_even_if_larger` 同步，供 `get_lossless_prefs` 快速读取
    pub lossless_write_even_if_larger: Mutex<bool>,
    pub job_semaphore: Arc<Semaphore>,
    pub cancel_flags: Mutex<HashMap<String, Arc<AtomicBool>>>,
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

pub(crate) fn emit_settings_updated(
    app: &AppHandle,
    settings: &OutputSettings,
) -> Result<(), String> {
    let snap = OutputSettingsSnapshot::from(settings);
    app.emit("settings-updated", snap)
        .map_err(|e| format!("emit settings-updated: {e}"))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LosslessPrefsSnapshot {
    pub lossless_write_even_if_larger: bool,
}

pub(crate) fn emit_lossless_prefs_updated(
    app: &AppHandle,
    lossless_write_even_if_larger: bool,
) -> Result<(), String> {
    let snap = LosslessPrefsSnapshot {
        lossless_write_even_if_larger,
    };
    app.emit("lossless-prefs-updated", snap)
        .map_err(|e| format!("emit lossless-prefs-updated: {e}"))
}

#[tauri::command]
pub fn get_lossless_prefs(state: State<AppState>) -> Result<LosslessPrefsSnapshot, String> {
    let v = state
        .lossless_write_even_if_larger
        .lock()
        .map_err(|e| e.to_string())?;
    Ok(LosslessPrefsSnapshot {
        lossless_write_even_if_larger: *v,
    })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetLosslessPrefsPayload {
    pub lossless_write_even_if_larger: bool,
}

#[tauri::command]
pub fn set_lossless_prefs(
    app: AppHandle,
    state: State<AppState>,
    payload: SetLosslessPrefsPayload,
) -> Result<(), String> {
    {
        let mut g = state
            .lossless_write_even_if_larger
            .lock()
            .map_err(|e| e.to_string())?;
        *g = payload.lossless_write_even_if_larger;
    }
    prefs::persist_lossless_write_even_if_larger(&app, payload.lossless_write_even_if_larger)?;
    emit_lossless_prefs_updated(&app, payload.lossless_write_even_if_larger)?;
    Ok(())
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
    prefs::persist_output_settings(&app, &settings)?;
    emit_settings_updated(&app, &settings)?;
    Ok(())
}

fn allow_input_path(app: &AppHandle, path: &str) -> Result<(), String> {
    let pb = PathBuf::from(path);
    app.fs_scope()
        .allow_file(pb.clone())
        .map_err(|e| e.to_string())?;
    if let Some(parent) = pb.parent() {
        app.fs_scope()
            .allow_directory(parent.to_path_buf(), false)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// 将用户拖入/选择的路径展开为图片文件列表（单层目录扫描；去重）。
fn expand_image_paths(paths: Vec<String>) -> Result<Vec<String>, String> {
    const IMAGE_EXT: &[&str] = &["png", "jpg", "jpeg", "webp"];

    let is_image_file = |p: &Path| -> bool {
        p.extension()
            .and_then(|e| e.to_str())
            .map(|e| {
                let e = e.to_ascii_lowercase();
                IMAGE_EXT.iter().any(|&ext| ext == e.as_str())
            })
            .unwrap_or(false)
    };

    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for p in paths {
        let pb = PathBuf::from(&p);
        if pb.is_file() {
            if is_image_file(&pb) {
                let s = p;
                if seen.insert(s.clone()) {
                    out.push(s);
                }
            }
        } else if pb.is_dir() {
            let rd =
                std::fs::read_dir(&pb).map_err(|e| format!("无法读取文件夹「{p}」: {e}"))?;
            for ent in rd {
                let ent = ent.map_err(|e| e.to_string())?;
                let path = ent.path();
                if path.is_file() && is_image_file(&path) {
                    let s = path.to_string_lossy().to_string();
                    if seen.insert(s.clone()) {
                        out.push(s);
                    }
                }
            }
        } else {
            return Err(format!("路径不存在或无法访问: {p}"));
        }
    }

    if out.is_empty() {
        return Err(
            "未找到 JPEG / PNG / WebP 图片（拖入文件夹时仅扫描直接子文件，不含子目录）".into(),
        );
    }

    Ok(out)
}

fn allow_enqueue_sources(app: &AppHandle, raw_paths: &[String]) -> Result<(), String> {
    for path in raw_paths {
        let pb = PathBuf::from(path);
        if pb.is_dir() {
            app.fs_scope()
                .allow_directory(pb.clone(), true)
                .map_err(|e| e.to_string())?;
        } else if pb.is_file() {
            allow_input_path(app, path)?;
        } else {
            return Err(format!("路径不存在: {path}"));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoFixturePayload {
    pub kind: JobKind,
    #[serde(default)]
    pub options: JobOptions,
}

/// 生成一张 256×256 渐变 PNG 写入临时目录并入队，便于本地验证管线（无需用户选文件）。
///
/// 注：早期实现复用 `testdata/1x1.png` 通过 `include_bytes!` 嵌入，但 1×1 PNG 经过
/// `CompressionType::Best` 重编码后体积反而略大（69B → 70B），导致无损流程总是
/// 返回 `written_path: None`，前端展示「已完成 · 未写入新文件」，给用户造成
/// 「无法压缩成功」的错觉。改为动态生成 256×256 渐变图（默认压缩存盘，约 57KB），
/// Best 重编码后可稳定缩小到 ~700B，演示更真实。
#[tauri::command]
pub fn enqueue_demo_fixture(
    app: AppHandle,
    state: State<AppState>,
    payload: DemoFixturePayload,
) -> Result<Vec<String>, String> {
    use image::{ImageBuffer, Rgb};

    let dir = std::env::temp_dir().join("mankr-origami-demo");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("demo-{}.png", uuid::Uuid::new_v4()));

    let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(256, 256, |x, y| {
        Rgb([
            (x.wrapping_add(y) & 0xff) as u8,
            (x & 0xff) as u8,
            (y & 0xff) as u8,
        ])
    });
    img.save_with_format(&path, image::ImageFormat::Png)
        .map_err(|e| format!("写入演示 PNG 失败: {e}"))?;

    let path_str = path.to_string_lossy().to_string();
    allow_input_path(&app, &path_str)?;
    let mut q = state.queue.lock().map_err(|e| e.to_string())?;
    let id = q.enqueue(path_str, payload.kind, payload.options);
    emit_queue_updated(&app, &q)?;
    Ok(vec![id.0])
}

#[tauri::command]
pub fn enqueue_paths(
    app: AppHandle,
    state: State<AppState>,
    payload: EnqueuePayload,
) -> Result<Vec<String>, String> {
    if payload.paths.is_empty() {
        return Err("未选择任何文件或文件夹".into());
    }
    allow_enqueue_sources(&app, &payload.paths)?;
    let expanded = expand_image_paths(payload.paths)?;
    for path in &expanded {
        allow_input_path(&app, path)?;
    }
    let mut q = state.queue.lock().map_err(|e| e.to_string())?;
    let mut ids = Vec::with_capacity(expanded.len());
    for path in expanded {
        let id = q.enqueue(path, payload.kind, payload.options.clone());
        ids.push(id.0);
    }
    emit_queue_updated(&app, &q)?;
    Ok(ids)
}

#[tauri::command]
pub fn cancel_job(app: AppHandle, state: State<AppState>, id: String) -> Result<(), String> {
    if let Ok(m) = state.cancel_flags.lock() {
        if let Some(f) = m.get(&id) {
            f.store(true, Ordering::Relaxed);
        }
    }
    let mut q = state.queue.lock().map_err(|e| e.to_string())?;
    q.cancel(&JobId(id)).map_err(|e| e.to_string())?;
    emit_queue_updated(&app, &q)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetryJobPayload {
    pub id: String,
    #[serde(default)]
    pub options: Option<JobOptions>,
}

#[tauri::command]
pub fn retry_job(app: AppHandle, state: State<AppState>, payload: RetryJobPayload) -> Result<(), String> {
    let mut q = state.queue.lock().map_err(|e| e.to_string())?;
    q.retry(&JobId(payload.id), payload.options)
        .map_err(|e| e.to_string())?;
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

/// 将排队任务标为运行中并在后台执行图片管线。
#[tauri::command]
pub fn start_job(app: AppHandle, state: State<AppState>, id: String) -> Result<(), String> {
    let job_id = JobId(id.clone());
    let (job, settings) = {
        let mut q = state.queue.lock().map_err(|e| e.to_string())?;
        q.start(&job_id).map_err(|e| e.to_string())?;

        let jb = q
            .job(&job_id)
            .ok_or_else(|| "任务不存在".to_string())?;
        let input_pb = PathBuf::from(&jb.input_path);
        let kind = jb.kind;
        let opts = jb.options.clone();
        if let Ok(meta) = std::fs::metadata(&input_pb) {
            let src = format_label_for_path(&input_pb);
            let tgt = match kind {
                JobKind::Lossless => lossless_target_format_label(&input_pb),
                JobKind::Convert => convert_target_format_label(&opts),
            };
            q.set_job_file_stats(&job_id, meta.len(), src, tgt)
                .map_err(|e| e.to_string())?;
        }

        let job = q
            .job(&job_id)
            .ok_or_else(|| "任务不存在".to_string())?
            .clone();
        let settings = state.settings.lock().map_err(|e| e.to_string())?.clone();
        emit_queue_updated(&app, &q)?;
        (job, settings)
    };

    let input = PathBuf::from(&job.input_path);
    let output = plan_output_path(&input, &settings, job.kind, &job.options);

    if let Some(parent) = output.parent() {
        let _ = app
            .fs_scope()
            .allow_directory(parent.to_path_buf(), false);
    }
    let _ = app.fs_scope().allow_file(output.clone());

    let flag = Arc::new(AtomicBool::new(false));
    {
        let mut m = state.cancel_flags.lock().map_err(|e| e.to_string())?;
        m.insert(id.clone(), flag.clone());
    }

    let sem = state.job_semaphore.clone();
    let app_handle = app.clone();
    let job_id_str = id.clone();

    tauri::async_runtime::spawn(async move {
        let _permit = match sem.acquire().await {
            Ok(p) => p,
            Err(_) => return,
        };

        let input_c = input.clone();
        let output_c = output.clone();
        let kind = job.kind;
        let options = job.options.clone();
        let flag_c = flag.clone();
        let app_progress = app_handle.clone();
        let jid_progress = job_id_str.clone();

        let processed = tauri::async_runtime::spawn_blocking(move || {
            let app_pb = app_progress;
            let jid_pb = jid_progress;
            process_file(
                input_c.as_path(),
                output_c.as_path(),
                kind,
                &options,
                flag_c.as_ref(),
                |p: f32| {
                    let app = app_pb.clone();
                    let jid = jid_pb.clone();
                    let _ = tauri::async_runtime::spawn(async move {
                        let state = app.state::<AppState>();
                        let mut q = match state.queue.lock() {
                            Ok(g) => g,
                            Err(_) => return,
                        };
                        let _ = q.update_progress(&JobId(jid), p);
                        let _ = emit_queue_updated(&app, &q);
                    });
                },
            )
        })
        .await;

        {
            let state = app_handle.state::<AppState>();
            let mut q = match state.queue.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            let jid = JobId(job_id_str.clone());
            let cancelled = matches!(q.job(&jid).map(|j| &j.status), Some(JobStatus::Cancelled));

            if !cancelled {
                match processed {
                    Ok(Ok(res)) => {
                        let path_str = res
                            .written_path
                            .as_ref()
                            .map(|p| p.to_string_lossy().to_string());
                        let _ = q.complete_success(&jid, path_str, res.output_size_bytes);
                    }
                    Ok(Err(msg)) => {
                        let _ = q.complete_failure(&jid, msg);
                    }
                    Err(e) => {
                        let _ = q.complete_failure(&jid, format!("任务线程异常: {e}"));
                    }
                }
            }
            let _ = emit_queue_updated(&app_handle, &q);
        }

        if let Ok(mut m) = app_handle.state::<AppState>().cancel_flags.lock() {
            m.remove(&job_id_str);
        }
    });

    Ok(())
}
