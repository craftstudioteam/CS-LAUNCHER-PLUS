//! PNG texture utilities for Minecraft resource-pack assets.
//!
//! Minecraft block/item textures are commonly small PNGs. Nearest-neighbor
//! scaling preserves their crisp pixel-art edges; mipmaps provide lower
//! resolution copies for distance sampling by a renderer that supports them.

use image::{imageops::FilterType, DynamicImage, GenericImageView, ImageFormat, RgbaImage};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureInfo {
    pub width: u32,
    pub height: u32,
    pub color_type: String,
    pub has_alpha: bool,
}

fn open_png(path: &Path) -> Result<DynamicImage, String> {
    image::open(path).map_err(|e| format!("could not decode {}: {e}", path.display()))
}

/// Read basic metadata from a PNG texture.
pub fn inspect_texture(path: impl AsRef<Path>) -> Result<TextureInfo, String> {
    let image = open_png(path.as_ref())?;
    let color = image.color();
    Ok(TextureInfo {
        width: image.width(),
        height: image.height(),
        color_type: format!("{color:?}"),
        has_alpha: color.has_alpha(),
    })
}

/// Resize a texture without blurring pixel-art edges.
///
/// This is useful for resource-pack variants and preview generation. It does
/// not change Minecraft's resource-pack metadata or install the result.
pub fn resize_nearest(
    input: impl AsRef<Path>,
    output: impl AsRef<Path>,
    width: u32,
    height: u32,
) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("texture dimensions must be greater than zero".into());
    }
    let source = open_png(input.as_ref())?;
    let resized = source.resize_exact(width, height, FilterType::Nearest);
    resized
        .save_with_format(output.as_ref(), ImageFormat::Png)
        .map_err(|e| format!("could not save PNG {}: {e}", output.as_ref().display()))
}

/// Generate a sequence of half-size PNG mipmaps (level_1, level_2, ...).
///
/// Level zero is the source image and is not written. Generation stops when
/// both dimensions reach 1 pixel. Lanczos filtering is used for smoother
/// distant sampling; use nearest-neighbor scaling for pixel-art enlargement.
pub fn generate_mipmaps(
    input: impl AsRef<Path>,
    output_dir: impl AsRef<Path>,
) -> Result<Vec<PathBuf>, String> {
    let source = open_png(input.as_ref())?;
    fs::create_dir_all(output_dir.as_ref())
        .map_err(|e| format!("could not create {}: {e}", output_dir.as_ref().display()))?;

    let mut current: RgbaImage = source.to_rgba8();
    let mut level = 1_u32;
    let mut written = Vec::new();

    while current.width() > 1 || current.height() > 1 {
        let next_width = (current.width() / 2).max(1);
        let next_height = (current.height() / 2).max(1);
        let next = image::imageops::resize(
            &current,
            next_width,
            next_height,
            FilterType::Triangle,
        );
        let path = output_dir.as_ref().join(format!("level_{level}.png"));
        next.save_with_format(&path, ImageFormat::Png)
            .map_err(|e| format!("could not save mipmap {}: {e}", path.display()))?;
        written.push(path);
        current = next;
        level += 1;
    }

    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn nearest_resize_preserves_source_pixel_colors() {
        let dir = std::env::temp_dir().join(format!("blaze-texture-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let input = dir.join("input.png");
        let output = dir.join("scaled.png");

        let mut pixels = RgbaImage::new(2, 2);
        pixels.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        pixels.put_pixel(1, 0, Rgba([0, 255, 0, 255]));
        pixels.put_pixel(0, 1, Rgba([0, 0, 255, 255]));
        pixels.put_pixel(1, 1, Rgba([255, 255, 0, 255]));
        pixels.save(&input).unwrap();

        resize_nearest(&input, &output, 4, 4).unwrap();
        let scaled = image::open(&output).unwrap().to_rgba8();
        assert_eq!(*scaled.get_pixel(0, 0), Rgba([255, 0, 0, 255]));
        assert_eq!(*scaled.get_pixel(3, 0), Rgba([0, 255, 0, 255]));
        assert_eq!(*scaled.get_pixel(0, 3), Rgba([0, 0, 255, 255]));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn mipmaps_reach_one_by_one() {
        let dir = std::env::temp_dir().join(format!("blaze-mipmap-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let input = dir.join("input.png");
        let output = dir.join("mips");
        RgbaImage::from_pixel(8, 4, Rgba([30, 40, 50, 255])).save(&input).unwrap();

        let paths = generate_mipmaps(&input, &output).unwrap();
        assert_eq!(paths.len(), 3);
        let last = image::open(paths.last().unwrap()).unwrap();
        assert_eq!(last.dimensions(), (1, 1));
        let _ = fs::remove_dir_all(dir);
    }
}
