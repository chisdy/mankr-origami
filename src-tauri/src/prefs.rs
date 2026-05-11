//! 输出设置持久化（tauri-plugin-store，与前端字段 camelCase 对齐）

use crate::settings::{OutputMode, OutputSettings};
use serde_json::json;
use tauri::{AppHandle, Runtime};
use tauri_plugin_store::StoreExt;

const OUTPUT_SETTINGS_STORE: &str = "output_settings.json";
const KEY_OUTPUT_MODE: &str = "outputMode";
const KEY_FIXED_DIRECTORY: &str = "fixedDirectory";
const KEY_LOSSLESS_WRITE_EVEN_IF_LARGER: &str = "losslessWriteEvenIfLarger";

fn normalize(mut s: OutputSettings) -> OutputSettings {
    if s.mode == OutputMode::FixedDirectory {
        if s
            .fixed_directory
            .as_ref()
            .map(|d| d.trim().is_empty())
            .unwrap_or(true)
        {
            s.mode = OutputMode::AlongsideSource;
            s.fixed_directory = None;
        }
    }
    s
}

/// 从磁盘 store 读取；文件不存在时得到默认空 store，仍返回默认设置。
pub fn load_output_settings<R: Runtime>(app: &AppHandle<R>) -> Result<OutputSettings, String> {
    let store = app
        .store(OUTPUT_SETTINGS_STORE)
        .map_err(|e| e.to_string())?;
    let mut s = OutputSettings::default();
    if let Some(v) = store.get(KEY_OUTPUT_MODE) {
        if let Some(m) = v.as_str() {
            s.mode = match m {
                "fixedDirectory" => OutputMode::FixedDirectory,
                _ => OutputMode::AlongsideSource,
            };
        }
    }
    if let Some(v) = store.get(KEY_FIXED_DIRECTORY) {
        if !v.is_null() {
            if let Some(st) = v.as_str() {
                let t = st.trim();
                if !t.is_empty() {
                    s.fixed_directory = Some(t.to_string());
                }
            }
        }
    }
    Ok(normalize(s))
}

pub fn persist_output_settings<R: Runtime>(
    app: &AppHandle<R>,
    settings: &OutputSettings,
) -> Result<(), String> {
    let store = app
        .store(OUTPUT_SETTINGS_STORE)
        .map_err(|e| e.to_string())?;
    let mode_str = match settings.mode {
        OutputMode::AlongsideSource => "alongsideSource",
        OutputMode::FixedDirectory => "fixedDirectory",
    };
    store.set(KEY_OUTPUT_MODE, json!(mode_str));
    match &settings.fixed_directory {
        Some(p) if !p.trim().is_empty() => store.set(KEY_FIXED_DIRECTORY, json!(p)),
        _ => store.set(KEY_FIXED_DIRECTORY, serde_json::Value::Null),
    }
    store.save().map_err(|e| e.to_string())
}

/// 无损：体积未减小时是否仍写出 `_origami` 文件（默认 false）
pub fn load_lossless_write_even_if_larger<R: Runtime>(app: &AppHandle<R>) -> bool {
    let Ok(store) = app.store(OUTPUT_SETTINGS_STORE) else {
        return false;
    };
    store
        .get(KEY_LOSSLESS_WRITE_EVEN_IF_LARGER)
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

pub fn persist_lossless_write_even_if_larger<R: Runtime>(
    app: &AppHandle<R>,
    value: bool,
) -> Result<(), String> {
    let store = app
        .store(OUTPUT_SETTINGS_STORE)
        .map_err(|e| e.to_string())?;
    store.set(KEY_LOSSLESS_WRITE_EVEN_IF_LARGER, json!(value));
    store.save().map_err(|e| e.to_string())
}
