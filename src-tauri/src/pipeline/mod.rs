//! 图片编解码管线：按 `JobKind` 调用无损或转换路径。

mod convert;
mod lossless;
pub mod paths;

use crate::models::{JobKind, JobOptions};
use crate::settings::OutputSettings;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub use paths::{output_extension_for_job, resolve_output_path};

/// 单文件处理结果：写出路径（可能因跳过优化为 `None`）与输出文件字节数
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessResult {
    pub written_path: Option<PathBuf>,
    pub output_size_bytes: Option<u64>,
}

/// 执行单文件处理。成功时返回输出路径与体积（跳过优化时二者均可为 `None`）。
pub fn process_file(
    input_path: &Path,
    output_path: &Path,
    kind: JobKind,
    options: &JobOptions,
    cancel: &AtomicBool,
    progress: impl Fn(f32) + Send,
) -> Result<ProcessResult, String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("已取消".to_string());
    }
    progress(0.06);
    let img = image::open(input_path)
        .map_err(|e| format!("无法打开图片: {e}"))?;
    if cancel.load(Ordering::Relaxed) {
        return Err("已取消".to_string());
    }
    progress(0.18);
    let out = match kind {
        JobKind::Lossless => lossless::process(
            &img,
            input_path,
            output_path,
            cancel,
            &progress,
            options.lossless_write_even_if_larger,
        ),
        JobKind::Convert => convert::process(&img, output_path, options, cancel, &progress),
    }?;
    progress(1.0);
    Ok(out)
}

pub fn plan_output_path(
    input_path: &Path,
    settings: &OutputSettings,
    kind: JobKind,
    options: &JobOptions,
) -> PathBuf {
    let ext = output_extension_for_job(kind, input_path, options);
    resolve_output_path(input_path, settings, ext)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ConvertTargetFormat;
    use crate::settings::{OutputMode, OutputSettings};
    use image::{Rgb, RgbImage};
    use std::sync::atomic::AtomicBool;

    fn fixture_1x1() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("testdata")
            .join("1x1.png")
    }

    #[test]
    fn lossless_png_writes_origami() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("patch.png");
        // 较大纯色图：默认 PNG 压缩较弱，再用 Best 重编码应能缩小体积（极小图可能仍跳过）
        let img = RgbImage::from_pixel(64, 64, Rgb([200u8, 100, 50]));
        img.save_with_format(&src, image::ImageFormat::Png).unwrap();
        let settings = OutputSettings::default();
        let out = plan_output_path(&src, &settings, JobKind::Lossless, &JobOptions::default());
        let cancel = AtomicBool::new(false);
        let r = process_file(
            &src,
            &out,
            JobKind::Lossless,
            &JobOptions::default(),
            &cancel,
            |_| {},
        )
        .unwrap();
        assert!(
            r.written_path.is_some(),
            "lossless png should usually shrink vs fast-compressed source"
        );
        assert!(out.exists());
    }

    /// 1×1 PNG 经 Best 重编码后常略大于源；开启「仍写出」时应生成 `_origami` 文件
    #[test]
    fn lossless_png_force_write_when_not_smaller() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("tiny.png");
        std::fs::copy(fixture_1x1(), &src).unwrap();
        let settings = OutputSettings::default();
        let out = plan_output_path(&src, &settings, JobKind::Lossless, &JobOptions::default());
        let cancel = AtomicBool::new(false);
        let r_skip = process_file(
            &src,
            &out,
            JobKind::Lossless,
            &JobOptions::default(),
            &cancel,
            |_| {},
        )
        .unwrap();
        assert!(
            r_skip.written_path.is_none(),
            "default should skip when re-encoded is not smaller"
        );
        let opts = JobOptions {
            lossless_write_even_if_larger: true,
            ..Default::default()
        };
        let r = process_file(&src, &out, JobKind::Lossless, &opts, &cancel, |_| {}).unwrap();
        assert!(r.written_path.is_some());
        assert!(out.exists());
    }

    #[test]
    fn convert_to_webp_lossless() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("in.png");
        std::fs::copy(fixture_1x1(), &src).unwrap();
        let out = plan_output_path(
            &src,
            &OutputSettings::default(),
            JobKind::Convert,
            &JobOptions {
                target_format: Some(ConvertTargetFormat::Webp),
                webp_lossless: Some(true),
                ..Default::default()
            },
        );
        let opts = JobOptions {
            target_format: Some(ConvertTargetFormat::Webp),
            webp_lossless: Some(true),
            ..Default::default()
        };
        let cancel = AtomicBool::new(false);
        let r = process_file(&src, &out, JobKind::Convert, &opts, &cancel, |_| {}).unwrap();
        assert!(r.written_path.is_some());
        assert!(out.exists());
    }

    #[test]
    fn resolve_alongside_and_fixed() {
        let input = Path::new("/Users/x/photo.png");
        let s1 = OutputSettings::default();
        assert_eq!(
            resolve_output_path(input, &s1, "png"),
            Path::new("/Users/x/photo_origami.png")
        );
        let s2 = OutputSettings {
            mode: OutputMode::FixedDirectory,
            fixed_directory: Some("/out".into()),
        };
        assert_eq!(
            resolve_output_path(input, &s2, "webp"),
            Path::new("/out/photo_origami.webp")
        );
    }
}
