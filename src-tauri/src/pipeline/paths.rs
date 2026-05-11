//! 输出路径：`{stem}_origami.{ext}`，与规范 §4 一致（不覆盖源文件）。

use crate::models::{ConvertTargetFormat, JobKind, JobOptions};
use crate::settings::{OutputMode, OutputSettings};
use std::path::{Path, PathBuf};

/// 无损模式：保持与源相同的「家族」扩展名。
pub fn lossless_output_ext(input: &Path) -> &'static str {
    match input
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "png",
        Some("jpg") | Some("jpeg") => "jpg",
        Some("webp") => "webp",
        _ => "png",
    }
}

pub fn convert_output_ext(options: &JobOptions) -> &'static str {
    match options
        .target_format
        .unwrap_or(ConvertTargetFormat::Webp)
    {
        ConvertTargetFormat::Jpeg => "jpg",
        ConvertTargetFormat::Png => "png",
        ConvertTargetFormat::Webp => "webp",
    }
}

pub fn output_extension_for_job(kind: JobKind, input: &Path, options: &JobOptions) -> &'static str {
    match kind {
        JobKind::Lossless => lossless_output_ext(input),
        JobKind::Convert => convert_output_ext(options),
    }
}

fn format_label_from_ext(ext: &str) -> String {
    match ext {
        "png" => "PNG",
        "jpg" | "jpeg" => "JPEG",
        "webp" => "WebP",
        _ => "图片",
    }
    .to_string()
}

/// 根据源文件扩展名得到展示用格式名（仅支持管线内的图片类型）
pub fn format_label_for_path(input: &Path) -> String {
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    format_label_from_ext(ext.as_str())
}

/// 无损任务输出与 `lossless_output_ext` 一致
pub fn lossless_target_format_label(input: &Path) -> String {
    format_label_from_ext(lossless_output_ext(input))
}

pub fn convert_target_format_label(options: &JobOptions) -> String {
    match options
        .target_format
        .unwrap_or(ConvertTargetFormat::Webp)
    {
        ConvertTargetFormat::Jpeg => "JPEG",
        ConvertTargetFormat::Png => "PNG",
        ConvertTargetFormat::Webp => "WebP",
    }
    .to_string()
}

pub fn resolve_output_path(input: &Path, settings: &OutputSettings, ext: &str) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let name = format!("{stem}_origami.{ext}");
    match settings.mode {
        OutputMode::AlongsideSource => input.with_file_name(name),
        OutputMode::FixedDirectory => {
            let dir = settings
                .fixed_directory
                .as_ref()
                .map(PathBuf::from)
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| {
                    input
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| PathBuf::from("."))
                });
            dir.join(name)
        }
    }
}
