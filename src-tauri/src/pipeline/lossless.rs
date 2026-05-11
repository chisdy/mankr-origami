//! 无损路径：PNG/WebP 重新编码；JPEG 在像素域重编码后仅当体积小于源文件才写出，否则跳过（不生成 `_origami` 文件）。

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::codecs::webp::WebPEncoder;
use image::{DynamicImage, ExtendedColorType, ImageEncoder};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use super::paths::lossless_output_ext;
use super::ProcessResult;

fn check_cancel(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err("已取消".to_string())
    } else {
        Ok(())
    }
}

/// 已写入则 `written_path` 为 `Some`；跳过（体积未下降且未开启「仍写出」）时二者均为 `None`。
pub fn process(
    img: &DynamicImage,
    input_path: &Path,
    output_path: &Path,
    cancel: &AtomicBool,
    progress: &impl Fn(f32),
    write_even_if_larger: bool,
) -> Result<ProcessResult, String> {
    check_cancel(cancel)?;
    progress(0.26);
    let orig_len = fs::metadata(input_path)
        .map(|m| m.len())
        .map_err(|e| e.to_string())?;

    let ext = lossless_output_ext(input_path);

    let out_bytes: Option<Vec<u8>> = match ext {
        "png" => {
            check_cancel(cancel)?;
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
            progress(0.48);
            Some(buf)
        }
        "webp" => {
            check_cancel(cancel)?;
            let mut buf = Vec::new();
            let rgba = img.to_rgba8();
            let enc = WebPEncoder::new_lossless(&mut buf);
            enc.write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                ExtendedColorType::Rgba8,
            )
            .map_err(|e| e.to_string())?;
            progress(0.48);
            Some(buf)
        }
        "jpg" => {
            check_cancel(cancel)?;
            let mut buf = Vec::new();
            let rgb = img.to_rgb8();
            let enc = JpegEncoder::new_with_quality(&mut buf, 100);
            enc.write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )
            .map_err(|e| e.to_string())?;
            progress(0.48);
            let new_len = buf.len() as u64;
            if new_len >= orig_len && !write_even_if_larger {
                return Ok(ProcessResult {
                    written_path: None,
                    output_size_bytes: None,
                });
            }
            Some(buf)
        }
        _ => {
            check_cancel(cancel)?;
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
            progress(0.48);
            Some(buf)
        }
    };

    let Some(bytes) = out_bytes else {
        return Ok(ProcessResult {
            written_path: None,
            output_size_bytes: None,
        });
    };

    if ext != "jpg" && (bytes.len() as u64) >= orig_len && !write_even_if_larger {
        return Ok(ProcessResult {
            written_path: None,
            output_size_bytes: None,
        });
    }

    check_cancel(cancel)?;
    progress(0.72);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(output_path, &bytes).map_err(|e| e.to_string())?;
    let output_size_bytes = fs::metadata(output_path).ok().map(|m| m.len());
    progress(0.94);
    Ok(ProcessResult {
        written_path: Some(output_path.to_path_buf()),
        output_size_bytes,
    })
}
