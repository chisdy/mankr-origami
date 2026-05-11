//! 格式转换 / 有损：JPEG、PNG（无损像素）、WebP（libwebp 有损或无损）。

use crate::models::{ConvertTargetFormat, JobOptions};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{DynamicImage, ExtendedColorType, ImageEncoder};
use super::ProcessResult;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

fn check_cancel(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err("已取消".to_string())
    } else {
        Ok(())
    }
}

pub fn process(
    img: &DynamicImage,
    output_path: &Path,
    options: &JobOptions,
    cancel: &AtomicBool,
    progress: &impl Fn(f32),
) -> Result<ProcessResult, String> {
    check_cancel(cancel)?;
    progress(0.30);
    let target = options.target_format.unwrap_or(ConvertTargetFormat::Webp);

    let bytes: Vec<u8> = match target {
        ConvertTargetFormat::Jpeg => {
            let q = options.jpeg_quality.unwrap_or(85).clamp(1, 100);
            let mut buf = Vec::new();
            let rgb = img.to_rgb8();
            let enc = JpegEncoder::new_with_quality(&mut buf, q);
            enc.write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )
            .map_err(|e| e.to_string())?;
            progress(0.58);
            buf
        }
        ConvertTargetFormat::Png => {
            let mut buf = Vec::new();
            let rgba = img.to_rgba8();
            let enc = PngEncoder::new_with_quality(
                &mut buf,
                CompressionType::Best,
                FilterType::Adaptive,
            );
            enc.write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                ExtendedColorType::Rgba8,
            )
            .map_err(|e| e.to_string())?;
            progress(0.58);
            buf
        }
        ConvertTargetFormat::Webp => {
            let rgba = img.to_rgba8();
            let dyn_rgba = DynamicImage::ImageRgba8(rgba);
            let encoder = webp::Encoder::from_image(&dyn_rgba).map_err(|e| e.to_string())?;
            if options.webp_lossless.unwrap_or(false) {
                encoder.encode_lossless().to_vec()
            } else {
                let q = options.webp_quality.unwrap_or(80.0).clamp(0.0, 100.0);
                let mem = encoder.encode(q);
                mem.to_vec()
            }
        }
    };

    check_cancel(cancel)?;
    progress(0.78);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(output_path, &bytes).map_err(|e| e.to_string())?;
    let output_size_bytes = fs::metadata(output_path).ok().map(|m| m.len());
    progress(0.95);
    Ok(ProcessResult {
        written_path: Some(output_path.to_path_buf()),
        output_size_bytes,
    })
}
