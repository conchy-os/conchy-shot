#![allow(dead_code)]

use anyhow::{bail, Context, Result};
use image::{DynamicImage, ImageFormat};
use libwayshot::{
    region::{LogicalRegion, Position, Region, Size as ShotSize},
    WayshotConnection,
};
use wayland_client::protocol::wl_output::Transform;

use crate::geometry::Rect;

pub fn apply_output_transform(image: DynamicImage, transform: Transform) -> DynamicImage {
    // Output captures are opaque. Some XRGB buffers leave the unused
    // byte at zero, which would make the frozen overlay and PNG invisible.
    let mut image = image.into_rgba8();
    for pixel in image.pixels_mut() {
        pixel.0[3] = 255;
    }
    let image = DynamicImage::ImageRgba8(image);
    match transform {
        Transform::_90 => image::imageops::rotate90(&image).into(),
        Transform::_180 => image::imageops::rotate180(&image).into(),
        Transform::_270 => image::imageops::rotate270(&image).into(),
        Transform::Flipped => image::imageops::flip_horizontal(&image).into(),
        Transform::Flipped90 => {
            let flipped = image::imageops::flip_horizontal(&image);
            image::imageops::rotate90(&flipped).into()
        }
        Transform::Flipped180 => {
            let flipped = image::imageops::flip_horizontal(&image);
            image::imageops::rotate180(&flipped).into()
        }
        Transform::Flipped270 => {
            let flipped = image::imageops::flip_horizontal(&image);
            image::imageops::rotate270(&flipped).into()
        }
        _ => image,
    }
}

#[derive(Debug, Clone)]
pub struct CaptureOutput {
    pub name: String,
    pub logical_rect: Rect,
    pub screenshot_with_pointer: DynamicImage,
    pub screenshot_without_pointer: DynamicImage,
}

#[derive(Debug, Clone)]
pub struct CaptureSnapshot {
    pub outputs: Vec<CaptureOutput>,
}

pub struct CaptureBackend {
    conn: WayshotConnection,
}

impl CaptureBackend {
    pub fn new() -> Result<Self> {
        let conn = WayshotConnection::new().context(
            "failed to connect to the capture backend; this compositor likely does not expose wlroots screenshot protocols",
        )?;
        Ok(Self { conn })
    }

    pub fn snapshot(&self) -> Result<CaptureSnapshot> {
        let mut outputs = Vec::new();
        for output in self.conn.get_all_outputs() {
            let logical_position = output.logical_position();
            let logical_size = output.logical_size();
            let with_pointer = self
                .conn
                .screenshot_single_output(output, true)
                .with_context(|| format!("failed to capture output {}", output.name))?;
            let without_pointer = self
                .conn
                .screenshot_single_output(output, false)
                .with_context(|| format!("failed to capture output {}", output.name))?;

            let with_pointer = apply_output_transform(with_pointer, output.transform);
            let without_pointer = apply_output_transform(without_pointer, output.transform);

            outputs.push(CaptureOutput {
                name: output.name.clone(),
                logical_rect: Rect::new(
                    logical_position.x,
                    logical_position.y,
                    logical_size.width as i32,
                    logical_size.height as i32,
                ),
                screenshot_with_pointer: with_pointer,
                screenshot_without_pointer: without_pointer,
            });
        }

        if outputs.is_empty() {
            anyhow::bail!("no outputs are available for capture");
        }

        Ok(CaptureSnapshot { outputs })
    }

    pub fn screenshot_region(&self, region: Rect, show_pointer: bool) -> Result<DynamicImage> {
        self.conn
            .screenshot(region_to_logical(region), show_pointer)
            .context("failed to capture screenshot region")
    }

    pub fn screenshot_output(
        &self,
        name: Option<&str>,
        show_pointer: bool,
    ) -> Result<DynamicImage> {
        if let Some(name) = name {
            let output = self
                .conn
                .get_all_outputs()
                .iter()
                .find(|output| output.name == name)
                .with_context(|| format!("unknown output `{name}`"))?;

            let image = self
                .conn
                .screenshot_single_output(output, show_pointer)
                .with_context(|| format!("failed to capture output {}", output.name))?;
            return Ok(apply_output_transform(image, output.transform));
        }

        let snapshot = self.snapshot()?;
        let output = detect_output_under_pointer(&snapshot.outputs).with_context(|| {
            format!(
                "failed to determine the current monitor from the pointer; pass `--output` explicitly. Known outputs: {}",
                self.describe_outputs()
            )
        })?;

        Ok(screenshot_variant(output, show_pointer))
    }

    pub fn describe_outputs(&self) -> String {
        self.conn
            .get_all_outputs()
            .iter()
            .map(|output| {
                let position = output.logical_position();
                let size = output.logical_size();
                format!(
                    "{} @ ({}, {}) {}x{}",
                    output.name, position.x, position.y, size.width, size.height
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn pixel_rect(rect: Rect, sx: f64, sy: f64) -> Rect {
    let x = |v: i32| (v as f64 * sx).round() as i32;
    let y = |v: i32| (v as f64 * sy).round() as i32;
    Rect::new(
        x(rect.x),
        y(rect.y),
        x(rect.right()) - x(rect.x),
        y(rect.bottom()) - y(rect.y),
    )
}

impl CaptureSnapshot {
    pub fn crop_and_stitch(
        &self,
        region: Rect,
        show_pointer: bool,
        annotations: &[crate::annotation::Annotation],
    ) -> Result<DynamicImage> {
        // A shared pixel grid keeps seams aligned across mixed-DPI outputs.
        let scale = self
            .outputs
            .iter()
            .filter(|o| region.intersection(&o.logical_rect).is_some())
            .map(|o| {
                o.screenshot_without_pointer.width() as f64 / o.logical_rect.width.max(1) as f64
            })
            .fold(1.0_f64, f64::max);
        let width = (region.width.max(1) as f64 * scale).round() as u32;
        let height = (region.height.max(1) as f64 * scale).round() as u32;
        let mut final_img = image::RgbaImage::new(width, height);

        for output in &self.outputs {
            let bounds = output.logical_rect;
            let Some(part) = region.intersection(&bounds) else {
                continue;
            };
            let src = if show_pointer {
                &output.screenshot_with_pointer
            } else {
                &output.screenshot_without_pointer
            };
            let crop = pixel_rect(
                part.translate(-bounds.x, -bounds.y),
                src.width() as f64 / bounds.width as f64,
                src.height() as f64 / bounds.height as f64,
            );
            let dst = pixel_rect(part.translate(-region.x, -region.y), scale, scale);
            let mut tile = src.crop_imm(
                crop.x as u32,
                crop.y as u32,
                crop.width as u32,
                crop.height as u32,
            );
            if crop.width != dst.width || crop.height != dst.height {
                tile = tile.resize_exact(
                    dst.width as u32,
                    dst.height as u32,
                    image::imageops::FilterType::Triangle,
                );
            }
            image::imageops::replace(&mut final_img, &tile, dst.x.into(), dst.y.into());
        }

        // Apply blur / pixelation annotations first
        for ann in annotations {
            if let crate::annotation::Annotation::Blur { rect, cell_size } = ann {
                let local_rect = pixel_rect(rect.translate(-region.x, -region.y), scale, scale);
                crate::annotation::apply_pixelate(
                    &mut final_img,
                    local_rect,
                    (*cell_size as f64 * scale).round() as u32,
                );
            }
        }

        // Apply vector annotations via Cairo
        if !annotations.is_empty() {
            let mut surface =
                cairo::ImageSurface::create(cairo::Format::ARgb32, width as i32, height as i32)?;
            {
                // Copy current pixels to cairo surface
                {
                    let mut data = surface.data()?;
                    for y in 0..height {
                        for x in 0..width {
                            let p = final_img.get_pixel(x, y);
                            let idx = ((y * width + x) * 4) as usize;
                            let a = p[3] as u32;
                            let premul = |c: u8| ((c as u32 * a + 127) / 255) as u8;
                            data[idx] = premul(p[2]); // B
                            data[idx + 1] = premul(p[1]); // G
                            data[idx + 2] = premul(p[0]); // R
                            data[idx + 3] = p[3]; // A
                        }
                    }
                }

                let cr = cairo::Context::new(&surface)?;
                cr.scale(scale, scale);
                for ann in annotations {
                    if !matches!(ann, crate::annotation::Annotation::Blur { .. }) {
                        let local_ann = ann.translate(-region.x, -region.y);
                        let _ = local_ann.paint(&cr);
                    }
                }
            }

            surface.flush();
            let data = surface.data()?;
            for y in 0..height {
                for x in 0..width {
                    let idx = ((y * width + x) * 4) as usize;
                    let b = data[idx];
                    let g = data[idx + 1];
                    let r = data[idx + 2];
                    let a = data[idx + 3];
                    let unpremul = |c: u8| {
                        if a == 0 {
                            0
                        } else {
                            ((c as u32 * 255) / a as u32).min(255) as u8
                        }
                    };
                    final_img.put_pixel(
                        x,
                        y,
                        image::Rgba([unpremul(r), unpremul(g), unpremul(b), a]),
                    );
                }
            }
        }

        Ok(DynamicImage::ImageRgba8(final_img))
    }
}

pub fn encode_png(image: &DynamicImage) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    image
        .write_to(&mut std::io::Cursor::new(&mut bytes), ImageFormat::Png)
        .context("failed to encode screenshot as png")?;
    Ok(bytes)
}

fn detect_output_under_pointer(outputs: &[CaptureOutput]) -> Result<&CaptureOutput> {
    if outputs.is_empty() {
        bail!("no outputs detected");
    }

    let mut changed: Vec<(&CaptureOutput, usize)> = outputs
        .iter()
        .map(|o| (o, diff_byte_count(o)))
        .filter(|(_, diff)| *diff > 0)
        .collect();

    match changed.len() {
        1 => Ok(changed[0].0),
        0 => Ok(&outputs[0]),
        _ => {
            // Pick output with smallest non-zero difference (closest to pointer size vs entire frame redraw)
            changed.sort_by_key(|(_, diff)| *diff);
            Ok(changed[0].0)
        }
    }
}

fn diff_byte_count(output: &CaptureOutput) -> usize {
    let with = output.screenshot_with_pointer.as_bytes();
    let without = output.screenshot_without_pointer.as_bytes();
    with.iter()
        .zip(without.iter())
        .filter(|(a, b)| a != b)
        .count()
}

fn screenshot_variant(output: &CaptureOutput, show_pointer: bool) -> DynamicImage {
    if show_pointer {
        output.screenshot_with_pointer.clone()
    } else {
        output.screenshot_without_pointer.clone()
    }
}

fn region_to_logical(region: Rect) -> LogicalRegion {
    LogicalRegion {
        inner: Region {
            position: Position {
                x: region.x,
                y: region.y,
            },
            size: ShotSize {
                width: region.width as u32,
                height: region.height as u32,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(pixel: [u8; 4]) -> DynamicImage {
        let mut buffer = image::RgbaImage::new(1, 1);
        buffer.put_pixel(0, 0, image::Rgba(pixel));
        DynamicImage::ImageRgba8(buffer)
    }

    fn output(
        name: &str,
        with_pointer: DynamicImage,
        without_pointer: DynamicImage,
    ) -> CaptureOutput {
        CaptureOutput {
            name: name.to_owned(),
            logical_rect: Rect::new(0, 0, 100, 100),
            screenshot_with_pointer: with_pointer,
            screenshot_without_pointer: without_pointer,
        }
    }

    #[test]
    fn detects_single_output_under_pointer() {
        let unchanged = image([10, 20, 30, 255]);
        let outputs = vec![
            output("HDMI-A-1", unchanged.clone(), unchanged),
            output("DP-1", image([255, 0, 0, 255]), image([0, 0, 0, 255])),
        ];

        let selected = detect_output_under_pointer(&outputs).expect("pointer output");

        assert_eq!(selected.name, "DP-1");
    }

    #[test]
    fn test_apply_output_transform_90() {
        let original = DynamicImage::new_rgba8(1920, 1080);
        let rotated = apply_output_transform(original, Transform::_90);
        assert_eq!(rotated.width(), 1080);
        assert_eq!(rotated.height(), 1920);
    }
}

#[test]
fn crop_keeps_native_pixels_at_double_scale() {
    let img = DynamicImage::ImageRgba8(image::RgbaImage::from_fn(8, 8, |x, y| {
        image::Rgba([x as u8, y as u8, 0, 255])
    }));
    let snap = CaptureSnapshot {
        outputs: vec![CaptureOutput {
            name: "test".into(),
            logical_rect: Rect::new(-4, 0, 4, 4),
            screenshot_with_pointer: img.clone(),
            screenshot_without_pointer: img,
        }],
    };
    let result = snap
        .crop_and_stitch(Rect::new(-2, 1, 2, 3), false, &[])
        .unwrap()
        .to_rgba8();
    assert_eq!(result.dimensions(), (4, 6));
    assert_eq!(result.get_pixel(3, 5).0, [7, 7, 0, 255]);
}

#[test]
fn unused_xrgb_byte_does_not_make_screenshots_transparent() {
    let source = image::RgbaImage::from_pixel(1, 1, image::Rgba([1, 2, 3, 0]));
    let out = apply_output_transform(source.into(), Transform::Normal);
    assert_eq!(out.to_rgba8().get_pixel(0, 0).0, [1, 2, 3, 255]);
}
