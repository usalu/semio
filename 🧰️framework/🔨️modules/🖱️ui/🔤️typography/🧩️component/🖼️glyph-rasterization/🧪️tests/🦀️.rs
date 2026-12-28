//! 🧪️ A temporary glyph probe agrees with the atlas without occupying its pages.
use super::*;

#[test]
fn paint_preflights_symbol_and_bitmap_but_probe_ignores_shelf_fullness() {
    let mut atlas = FontAtlas::builtin();
    atlas.width = 12; atlas.height = 18; atlas.pixels = vec![0; 216];
    atlas.try_ensure_glyph_for(TextFace::Sans, 'A', 16.0).unwrap();
    let before = atlas.pixels.clone();
    for ch in ['B', '→'] {
        assert!(matches!(atlas.try_ensure_glyph_for(TextFace::Sans, ch, 16.0), Err(GlyphAdmissionRefusal::Full)));
        assert!(atlas.probe_glyph_for(TextFace::Sans, ch, 16.0).is_some());
        assert_eq!(atlas.pixels, before);
    }
    assert!(matches!(atlas.rasterize_bitmap_glyph('B', 16.0, true), Err(GlyphAdmissionRefusal::Full)));
    assert!(atlas.rasterize_symbol_glyph("", 16.0, true).unwrap().is_none());
}

#[test]
fn probe_matches_packed_glyph_and_does_not_change_atlas_ownership() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let face = TextFace::from_catalog_family(row["face"].as_str().unwrap()).unwrap();
        let ch = row["text"].as_str().unwrap().chars().next().unwrap();
        let size = row["size"].as_f64().unwrap() as f32;
        let scale = row["scale"].as_f64().unwrap() as f32;
        let mut probed = FontAtlas::shaped_default();
        let mut packed = FontAtlas::shaped_default();
        probed.set_raster_scale(scale); packed.set_raster_scale(scale);
        let before = (probed.glyphs.len(), probed.sized.len(), probed.cursor_x, probed.cursor_y, probed.color_cursor_x, probed.color_cursor_y, probed.dirty, probed.color_dirty);
        let actual = probed.probe_glyph_for(face,ch,size).unwrap();
        let expected = *packed.ensure_glyph_for(face,ch,size);
        assert_eq!((actual.width,actual.height,actual.is_color),(expected.width,expected.height,expected.is_color));
        if let Some(em) = row["oracleEm"].as_f64() { assert!((actual.advance - em as f32 * size).abs() < 0.02); }
        for (left,right) in [(actual.advance,expected.advance),(actual.bearing_x,expected.bearing_x),(actual.bearing_y,expected.bearing_y),(actual.raster_scale,expected.raster_scale)] { assert!((left-right).abs()<0.0001); }
        assert_eq!(before,(probed.glyphs.len(), probed.sized.len(), probed.cursor_x, probed.cursor_y, probed.color_cursor_x, probed.color_cursor_y, probed.dirty, probed.color_dirty));
        let count = packed.glyphs.len();
        let cached = packed.probe_glyph_for(face,ch,size).unwrap();
        assert_eq!(count,packed.glyphs.len());
        assert_eq!((cached.width,cached.height,cached.advance),(expected.width,expected.height,expected.advance));
    }
    let mut atlas = FontAtlas::shaped_default();
    for size in fixture["rejected"].as_array().unwrap() { assert!(atlas.probe_glyph_for(TextFace::Sans,'A',size.as_f64().unwrap() as f32).is_none()); }
    assert!(atlas.probe_glyph_for(TextFace::Sans,'A',f32::NAN).is_none());
    atlas.set_raster_scale(2.0);
    assert!(atlas.probe_glyph_for(TextFace::Sans,'A',64.5).is_none());
}
