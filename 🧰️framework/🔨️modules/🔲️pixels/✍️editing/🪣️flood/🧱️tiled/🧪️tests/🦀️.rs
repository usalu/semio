//! 🧪️ The tiled flood equals `flood_selection` on tortuous noise.
use super::super::flood_selection;
use super::*;
use crate::RasterImage;

#[test]
fn the_tiled_flood_covers_what_the_whole_image_flood_covers() {
    let mut state = 7_u32;
    let (width, height) = (420_u32, 310_u32);
    let pixels = (0..width * height)
        .flat_map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            if state >> 24 < 150 { [10, 10, 10, 255] } else { [200, 0, 0, 255] }
        })
        .collect();
    let image = RasterImage { width, height, pixels };
    for (x, y) in [(0, 0), (210, 150), (419, 309), (128, 128)] {
        let mut flood = TiledFlood::new(width, height, x, y, 5).expect("seed");
        let mut tiles = Vec::new();
        while let Some(tile) = flood.wanted() {
            let samples: Vec<u8> = (tile.y..tile.y + tile.height).flat_map(|row| image.pixels[((row * width + tile.x) * 4) as usize..((row * width + tile.x + tile.width) * 4) as usize].to_vec()).collect();
            flood.visit(&samples, None).expect("tile");
            if !tiles.contains(&tile) {
                tiles.push(tile);
            }
        }
        let mut mask = vec![0; (width * height) as usize];
        for tile in tiles {
            let Some(coverage) = flood.coverage(tile) else { continue };
            for row in 0..tile.height {
                let at = ((tile.y + row) * width + tile.x) as usize;
                mask[at..at + tile.width as usize].copy_from_slice(&coverage[(row * tile.width) as usize..((row + 1) * tile.width) as usize]);
            }
        }
        assert_eq!(mask, flood_selection(&image, x, y, 5, None).expect("flood"), "seed {x} {y}");
    }
}
