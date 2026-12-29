use anyhow::{anyhow, Context, Result};
use image::imageops::FilterType;
use image::{GenericImage, GenericImageView, Rgba, RgbaImage};
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WAV_SAMPLE_RATE: u32 = 44_100;
const WAV_CHANNELS: u16 = 1;
const WAV_BITS_PER_SAMPLE: u16 = 16;

#[derive(Debug, Clone, Serialize)]
pub struct ExportedImage {
    pub index: usize,
    pub exported_file: String,
    pub original_name: String,
    pub html_src: String,
    pub is_generated: bool,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportedAudio {
    pub index: usize,
    pub original_names: Vec<String>,
    pub exported_file: String,
    pub label: String,
    pub is_merged: bool,
    pub duration_s: f64,
}

pub struct MediaManager {
    pub content_dir: PathBuf,
    pub images_out_dir: PathBuf,
    pub audio_out_dir: PathBuf,
    pub github_post_base: String,
    next_idx: usize,
    next_audio_idx: usize,
    seen_images: HashMap<String, ExportedImage>,
    pub images: Vec<ExportedImage>,
    pub audios: Vec<ExportedAudio>,
    pub cover_file: Option<String>,
}

impl MediaManager {
    pub fn new(
        content_dir: PathBuf,
        export_root: &Path,
        github_post_base: String,
    ) -> Result<Self> {
        let images_out_dir = export_root.join("images");
        let audio_out_dir = export_root.join("audio");
        fs::create_dir_all(&images_out_dir)?;
        fs::create_dir_all(&audio_out_dir)?;
        Ok(Self {
            content_dir,
            images_out_dir,
            audio_out_dir,
            github_post_base,
            next_idx: 1,
            next_audio_idx: 1,
            seen_images: HashMap::new(),
            images: Vec::new(),
            audios: Vec::new(),
            cover_file: None,
        })
    }

    pub fn register_local_image(&mut self, rel_src: &str) -> Result<ExportedImage> {
        let clean = rel_src.trim_start_matches("./");
        if let Some(existing) = self.seen_images.get(clean) {
            return Ok(existing.clone());
        }

        let src_path = self.content_dir.join(clean);
        let file_name = Path::new(clean)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("image.jpg");

        let idx = self.next_idx;
        self.next_idx += 1;

        let exported_name = format!("{idx:02}-{file_name}");
        let dst_path = self.images_out_dir.join(&exported_name);

        let (w, h) = if src_path.exists() {
            fs::copy(&src_path, &dst_path).with_context(|| {
                format!(
                    "Failed to copy image {} -> {}",
                    src_path.display(),
                    dst_path.display()
                )
            })?;
            image::image_dimensions(&dst_path).unwrap_or((0, 0))
        } else {
            (0, 0)
        };

        let html_src = format!("{}/{clean}", self.github_post_base.trim_end_matches('/'));

        let rec = ExportedImage {
            index: idx,
            exported_file: format!("images/{exported_name}"),
            original_name: clean.to_string(),
            html_src,
            is_generated: false,
            width: w,
            height: h,
        };

        // First real content image becomes default 2.35:1 WeChat cover candidate
        if self.cover_file.is_none() && src_path.exists() {
            if let Ok(cover_rel) = self.generate_cover(&src_path) {
                self.cover_file = Some(cover_rel);
            }
        }

        self.seen_images.insert(clean.to_string(), rec.clone());
        self.images.push(rec.clone());
        Ok(rec)
    }

    pub fn register_generated_image(&mut self, stem: &str, ext: &str) -> (PathBuf, ExportedImage) {
        let idx = self.next_idx;
        self.next_idx += 1;
        let exported_name = format!("{idx:02}-{stem}.{ext}");
        let abs_path = self.images_out_dir.join(&exported_name);

        // Generated Mermaid/compare images don't exist on GitHub Pages, so point to local bundle file.
        let html_src = format!("images/{exported_name}");

        let rec = ExportedImage {
            index: idx,
            exported_file: format!("images/{exported_name}"),
            original_name: format!("{stem}.{ext}"),
            html_src,
            is_generated: true,
            width: 0,
            height: 0,
        };
        (abs_path, rec)
    }

    pub fn finalize_generated_image(&mut self, mut rec: ExportedImage, abs_path: &Path) -> ExportedImage {
        if let Ok((w, h)) = image::image_dimensions(abs_path) {
            rec.width = w;
            rec.height = h;
        }
        self.images.push(rec.clone());
        rec
    }

    /// Converts a standalone audio clip to WeChat-accepted 16-bit 44.1kHz mono WAV via macOS `afconvert`.
    pub fn register_standalone_audio(
        &mut self,
        rel_src: &str,
        label: &str,
        work_dir: &Path,
    ) -> Result<ExportedAudio> {
        let clean = rel_src.trim_start_matches("./");
        let src_path = self.content_dir.join(clean);
        let stem = Path::new(clean)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("audio");

        let idx = self.next_audio_idx;
        self.next_audio_idx += 1;
        let out_name = format!("{idx:02}-{stem}.wav");
        let out_path = self.audio_out_dir.join(&out_name);

        let duration_s = if src_path.exists() {
            let pcm = convert_to_pcm_samples(&src_path, work_dir, &format!("single_{idx}"))?;
            write_canonical_wav(&out_path, &pcm)?;
            pcm.len() as f64 / (WAV_SAMPLE_RATE as f64 * 2.0)
        } else {
            0.0
        };

        let rec = ExportedAudio {
            index: idx,
            original_names: vec![clean.to_string()],
            exported_file: format!("audio/{out_name}"),
            label: if label.is_empty() {
                stem.to_string()
            } else {
                label.to_string()
            },
            is_merged: false,
            duration_s: (duration_s * 10.0).round() / 10.0,
        };
        self.audios.push(rec.clone());
        Ok(rec)
    }

    /// Concatenates multiple audio clips (e.g. from a table) into one WeChat-ready WAV with silence gaps.
    pub fn register_merged_audio(
        &mut self,
        rel_srcs: &[String],
        label: &str,
        pause_s: f64,
        work_dir: &Path,
    ) -> Result<ExportedAudio> {
        let idx = self.next_audio_idx;
        self.next_audio_idx += 1;
        let out_name = format!("{idx:02}-table-pronunciations-merged.wav");
        let out_path = self.audio_out_dir.join(&out_name);

        let pause_bytes =
            ((WAV_SAMPLE_RATE as f64 * pause_s).round() as usize) * (WAV_BITS_PER_SAMPLE as usize / 8);
        let silence = vec![0u8; pause_bytes];

        let mut merged_pcm = Vec::new();
        let mut originals = Vec::new();
        for (i, raw) in rel_srcs.iter().enumerate() {
            let clean = raw.trim_start_matches("./");
            originals.push(clean.to_string());
            let src_path = self.content_dir.join(clean);
            if !src_path.exists() {
                continue;
            }
            if !merged_pcm.is_empty() {
                merged_pcm.extend_from_slice(&silence);
            }
            let pcm = convert_to_pcm_samples(&src_path, work_dir, &format!("merge_{idx}_{i}"))?;
            merged_pcm.extend_from_slice(&pcm);
        }

        write_canonical_wav(&out_path, &merged_pcm)?;
        let duration_s = merged_pcm.len() as f64 / (WAV_SAMPLE_RATE as f64 * 2.0);

        let rec = ExportedAudio {
            index: idx,
            original_names: originals,
            exported_file: format!("audio/{out_name}"),
            label: label.to_string(),
            is_merged: true,
            duration_s: (duration_s * 10.0).round() / 10.0,
        };
        self.audios.push(rec.clone());
        Ok(rec)
    }

    /// Generates a 900x383 (2.35:1) center-cropped WeChat article cover image.
    pub fn generate_cover(&self, src_path: &Path) -> Result<String> {
        let img = image::open(src_path)?;
        let (w, h) = img.dimensions();
        let target_w = 900u32;
        let target_h = 383u32;
        let target_ratio = target_w as f64 / target_h as f64;
        let src_ratio = w as f64 / h as f64;

        let cropped = if src_ratio > target_ratio {
            let new_w = (h as f64 * target_ratio).round() as u32;
            let x0 = (w.saturating_sub(new_w)) / 2;
            img.crop_imm(x0, 0, new_w.min(w), h)
        } else {
            let new_h = (w as f64 / target_ratio).round() as u32;
            let y0 = (h.saturating_sub(new_h)) / 2;
            img.crop_imm(0, y0, w, new_h.min(h))
        };

        let resized = cropped.resize_exact(target_w, target_h, FilterType::Lanczos3);
        let out_path = self.images_out_dir.join("00-cover-2.35x1.jpg");
        resized.to_rgb8().save(&out_path)?;
        Ok("images/00-cover-2.35x1.jpg".to_string())
    }

    /// Composites a `{{ <compare /> }}` before/after pair into a clean side-by-side PNG.
    pub fn composite_compare(&mut self, before_rel: &str, after_rel: &str) -> Result<ExportedImage> {
        let b_path = self.content_dir.join(before_rel.trim_start_matches("./"));
        let a_path = self.content_dir.join(after_rel.trim_start_matches("./"));
        let b_img = image::open(&b_path)
            .with_context(|| format!("Failed to open compare before image {}", b_path.display()))?;
        let a_img = image::open(&a_path)
            .with_context(|| format!("Failed to open compare after image {}", a_path.display()))?;

        let target_h = b_img.height().min(a_img.height()).min(900);
        let b_w = ((b_img.width() as f64 / b_img.height() as f64) * target_h as f64).round() as u32;
        let a_w = ((a_img.width() as f64 / a_img.height() as f64) * target_h as f64).round() as u32;
        let b_res = b_img.resize_exact(b_w, target_h, FilterType::Lanczos3).to_rgba8();
        let a_res = a_img.resize_exact(a_w, target_h, FilterType::Lanczos3).to_rgba8();

        let gap = 12u32;
        let mut canvas = RgbaImage::from_pixel(b_w + gap + a_w, target_h, Rgba([255, 255, 255, 255]));
        canvas.copy_from(&b_res, 0, 0)?;
        canvas.copy_from(&a_res, b_w + gap, 0)?;

        let stem = format!(
            "compare-{}",
            Path::new(before_rel)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("pair")
        );
        let (abs_path, rec) = self.register_generated_image(&stem, "jpg");
        image::DynamicImage::ImageRgba8(canvas).to_rgb8().save(&abs_path)?;
        Ok(self.finalize_generated_image(rec, &abs_path))
    }
}

fn convert_to_pcm_samples(src: &Path, work_dir: &Path, tag: &str) -> Result<Vec<u8>> {
    let tmp_wav = work_dir.join(format!("tmp_{tag}.wav"));
    let output = Command::new("/usr/bin/afconvert")
        .args(["-f", "WAVE", "-d", "LEI16@44100", "-c", "1"])
        .arg(src)
        .arg(&tmp_wav)
        .output()
        .with_context(|| format!("Failed to run /usr/bin/afconvert on {}", src.display()))?;

    if !output.status.success() || !tmp_wav.exists() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!(
            "afconvert failed for {}: {}",
            src.display(),
            stderr
        ));
    }

    let bytes = fs::read(&tmp_wav)?;
    let _ = fs::remove_file(&tmp_wav);
    extract_wav_data_chunk(&bytes)
        .with_context(|| format!("Failed to parse WAV data chunk from {}", src.display()))
}

/// Walks RIFF/WAVE chunks cleanly (skipping macOS `FLLR`/`JUNK` padding chunks) and returns raw PCM data.
fn extract_wav_data_chunk(wav: &[u8]) -> Result<Vec<u8>> {
    if wav.len() < 12 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return Err(anyhow!("Not a valid RIFF/WAVE file"));
    }
    let mut pos = 12usize;
    while pos + 8 <= wav.len() {
        let id = &wav[pos..pos + 4];
        let size = u32::from_le_bytes(wav[pos + 4..pos + 8].try_into()?) as usize;
        let data_start = pos + 8;
        let data_end = (data_start + size).min(wav.len());
        if id == b"data" {
            return Ok(wav[data_start..data_end].to_vec());
        }
        // Chunks are word-aligned (even offset)
        pos = data_start + size + (size % 2);
    }
    Err(anyhow!("No `data` chunk found in WAV"))
}

fn write_canonical_wav(out_path: &Path, pcm_data: &[u8]) -> Result<()> {
    let data_len = pcm_data.len() as u32;
    let riff_len = 36u32.saturating_add(data_len);
    let byte_rate = WAV_SAMPLE_RATE * (WAV_CHANNELS as u32) * (WAV_BITS_PER_SAMPLE as u32 / 8);
    let block_align = WAV_CHANNELS * (WAV_BITS_PER_SAMPLE / 8);

    let mut buf = Vec::with_capacity(44 + pcm_data.len());
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&riff_len.to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // PCM fmt chunk size
    buf.extend_from_slice(&1u16.to_le_bytes()); // AudioFormat = 1 (PCM)
    buf.extend_from_slice(&WAV_CHANNELS.to_le_bytes());
    buf.extend_from_slice(&WAV_SAMPLE_RATE.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&block_align.to_le_bytes());
    buf.extend_from_slice(&WAV_BITS_PER_SAMPLE.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    buf.extend_from_slice(pcm_data);

    fs::write(out_path, buf)
        .with_context(|| format!("Failed to write WAV {}", out_path.display()))?;
    Ok(())
}
