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
        "heic" | "heif" => "HEIC",
        _ => "图片",
    }
    .to_string()
}

/// 是否为 HEIF 容器（Apple HEIC 等）；无损管线不支持，需在格式转换中解码再输出。
pub fn is_heif_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "heic" | "heif"))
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
    let base_name = format!("{stem}_origami.{ext}");
    match settings.mode {
        OutputMode::AlongsideSource => {
            let dir = input.parent().unwrap_or_else(|| Path::new("."));
            avoid_collision(dir, &base_name)
        }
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
            avoid_collision(&dir, &base_name)
        }
    }
}

/// 规避输出文件名碰撞：`photo_origami.png` 已存在时改为
/// `photo_origami_1.png`、`photo_origami_2.png`……（最多 9999）。
///
/// 规范 §4.3 默认不覆盖源/历史输出；固定目录模式下，不同源文件夹的同名文件
/// （如 /a/photo.png 与 /b/photo.png）会汇聚到同一输出目录，必须避免静默覆盖。
fn avoid_collision(dir: &Path, base_name: &str) -> PathBuf {
    let candidate = dir.join(base_name);
    if !candidate.exists() {
        return candidate;
    }
    // 拆分 name.ext 以在尾部插入序号
    let (stem_part, ext_part) = match base_name.rfind('.') {
        Some(idx) => (&base_name[..idx], &base_name[idx..]), // ext_part 含 '.'
        None => (base_name, ""),
    };
    for n in 1..=9999u32 {
        let name = format!("{stem_part}_{n}{ext_part}");
        let c = dir.join(&name);
        if !c.exists() {
            return c;
        }
    }
    // 极端情况（同基名已有 1 万个文件）回退到基础名，由调用方写盘覆盖
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{OutputMode, OutputSettings};

    #[test]
    fn no_collision_returns_base_name() {
        let tmp = tempfile::tempdir().unwrap();
        let input = tmp.path().join("photo.png");
        std::fs::write(&input, b"x").unwrap();
        let s = OutputSettings::default();
        let out = resolve_output_path(&input, &s, "png");
        assert_eq!(out.file_name().unwrap(), "photo_origami.png");
    }

    #[test]
    fn collision_appends_numeric_suffix_alongside() {
        let tmp = tempfile::tempdir().unwrap();
        let input = tmp.path().join("photo.png");
        std::fs::write(&input, b"x").unwrap();
        // 预先占用基础名
        std::fs::write(tmp.path().join("photo_origami.png"), b"old").unwrap();
        let s = OutputSettings::default();
        let out = resolve_output_path(&input, &s, "png");
        assert_eq!(out.file_name().unwrap(), "photo_origami_1.png");
        assert!(!out.exists(), "should not have written, only resolved path");
    }

    #[test]
    fn fixed_dir_same_stem_different_sources_do_not_collide() {
        let tmp = tempfile::tempdir().unwrap();
        let out_dir = tmp.path().join("out");
        std::fs::create_dir_all(&out_dir).unwrap();
        let s = OutputSettings {
            mode: OutputMode::FixedDirectory,
            fixed_directory: Some(out_dir.to_string_lossy().into_owned()),
        };
        // /a/photo.png 与 /b/photo.png 汇聚到同一输出目录
        let a = tmp.path().join("a").join("photo.png");
        let b = tmp.path().join("b").join("photo.png");
        let out_a = resolve_output_path(&a, &s, "webp");
        std::fs::write(&out_a, b"x").unwrap(); // 模拟首次写出
        let out_b = resolve_output_path(&b, &s, "webp");
        assert_ne!(out_a, out_b, "second source must not overwrite first");
        assert_eq!(out_b.file_name().unwrap(), "photo_origami_1.webp");
    }

    #[test]
    fn collision_skips_existing_numeric_variants() {
        let tmp = tempfile::tempdir().unwrap();
        let input = tmp.path().join("photo.png");
        std::fs::write(&input, b"x").unwrap();
        std::fs::write(tmp.path().join("photo_origami.png"), b"").unwrap();
        std::fs::write(tmp.path().join("photo_origami_1.png"), b"").unwrap();
        std::fs::write(tmp.path().join("photo_origami_2.png"), b"").unwrap();
        let s = OutputSettings::default();
        let out = resolve_output_path(&input, &s, "png");
        assert_eq!(out.file_name().unwrap(), "photo_origami_3.png");
    }
}
