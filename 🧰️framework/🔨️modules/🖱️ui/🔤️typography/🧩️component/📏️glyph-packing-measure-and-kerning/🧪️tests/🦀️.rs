//! 🧪️ Failed atlas admission must preserve every earlier placement.
use super::*;

fn raster(width: u32, height: u32, color: bool) -> RasterizedGlyph {
    RasterizedGlyph { bitmap: vec![37; width as usize * height as usize * if color { 4 } else { 1 }], width, height, bearing_x: 0.0, bearing_y: 0.0, advance: 4.0, raster_scale: 1.0, is_color: color }
}

#[test]
fn alpha_and_color_refusals_do_not_change_live_entries() {
    for color in [false, true] {
        let mut atlas = FontAtlas::builtin();
        atlas.width = 8; atlas.height = 8; atlas.pixels = vec![0; 64];
        atlas.color_width = 8; atlas.color_height = 8; atlas.color_pixels = vec![0; 256];
        let first = (TextFace::Sans, 'A', FontAtlas::quantize_size(16.0));
        atlas.pack_glyph(first, raster(3, 3, color)).unwrap();
        let saved = atlas.glyphs.get(&first).unwrap();
        let entry = (saved.atlas_x, saved.atlas_y, saved.width, saved.height, saved.advance);
        let pixels = atlas.pixels.clone(); let color_pixels = atlas.color_pixels.clone();
        let dirty = (atlas.dirty, atlas.color_dirty);
        let shelf = (atlas.cursor_x, atlas.cursor_y, atlas.row_height, atlas.color_cursor_x, atlas.color_cursor_y, atlas.color_row_height);
        let rejected = (TextFace::Sans, 'B', FontAtlas::quantize_size(16.0));
        assert_eq!(atlas.pack_glyph(rejected, raster(8, 2, color)), Err(GlyphAdmissionRefusal::Full));
        assert_eq!((atlas.cursor_x, atlas.cursor_y, atlas.row_height, atlas.color_cursor_x, atlas.color_cursor_y, atlas.color_row_height), shelf);
        assert_eq!(atlas.pixels, pixels); assert_eq!(atlas.color_pixels, color_pixels);
        assert_eq!((atlas.dirty, atlas.color_dirty), dirty);
        let saved = atlas.glyphs.get(&first).unwrap();
        assert_eq!((saved.atlas_x, saved.atlas_y, saved.width, saved.height, saved.advance), entry);
        assert!(!atlas.glyphs.contains_key(&rejected));
    }
}

#[test]
fn ordinary_glyph_admission_reports_a_full_page_without_touching_existing_pixels() {
    let mut atlas = FontAtlas::builtin();
    atlas.width = 32; atlas.height = 32; atlas.pixels = vec![0; 1024];
    let first = *atlas.try_ensure_glyph_for(TextFace::Sans, 'A', 16.0).unwrap();
    atlas.cursor_y = 31;
    let before = atlas.pixels.clone();
    assert!(matches!(atlas.try_ensure_glyph_for(TextFace::Sans, 'B', 16.0), Err(GlyphAdmissionRefusal::Full)));
    assert_eq!(atlas.pixels, before);
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { atlas.ensure_glyph_for(TextFace::Sans, 'B', 16.0); })).is_err());
    assert_eq!(atlas.pixels, before);
    let again = atlas.try_ensure_glyph_for(TextFace::Sans, 'A', 16.0).unwrap();
    assert_eq!((again.atlas_x, again.atlas_y, again.advance), (first.atlas_x, first.atlas_y, first.advance));
}
