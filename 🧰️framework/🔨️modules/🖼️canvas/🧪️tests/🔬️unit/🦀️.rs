use super::text;
use super::theme;
use super::{Point, Scene};
use semio_framework_canvas_assets::testkit::install_repository_assets;

#[test]
fn scale_scene_for_device_pixel_ratio_scales_logical_scene() {
    install_repository_assets();
    let mut scene = Scene::new();
    text::append_label(&mut scene, "A", Point::new(10.0, 10.0), 12.0, theme::default_icon_fg(), theme::default_icon_bg());
    let logical = scene.path_count();
    let scaled = super::render::scale_scene_for_device_pixel_ratio(scene, 2.0);
    assert!(scaled.path_count() >= logical);
    let identity = super::render::scale_scene_for_device_pixel_ratio(Scene::new(), 1.0);
    assert_eq!(identity.path_count(), 0);
}

#[test]
fn append_label_renders_glyphs() {
    install_repository_assets();
    let mut scene = Scene::new();
    text::append_label(&mut scene, "Zürich", Point::new(40.0, 40.0), 14.0, theme::default_icon_fg(), theme::default_icon_bg());
    assert!(!scene.path_count().eq(&0));
    let mut empty = Scene::new();
    text::append_label(&mut empty, "  ", Point::new(0.0, 0.0), 14.0, theme::default_icon_fg(), theme::default_icon_bg());
    assert!(empty.is_empty());
}

#[test]
fn label_advance_excludes_outer_padding() {
    let px = 14.0;
    let (box_w, _) = text::label_extent("MATCH", px);
    let advance = text::label_advance("MATCH", px);
    assert!(box_w > advance);
    assert_eq!(advance, text::label_table_width("MATCH", px));
}

#[test]
fn label_byte_world_x_of_a_shaped_line_stays_within_the_table_advance() {
    install_repository_assets();
    let line = "MATCH";
    let x0 = text::label_byte_world_x(line, 0, 0.0, 14.0);
    let x5 = text::label_byte_world_x(line, 5, 0.0, 14.0);
    let table = text::label_advance("MATCH", 14.0);
    assert!((x5 - x0 - table).abs() < table * 0.08, "shaped {} table {table}", x5 - x0);
}

#[test]
fn label_extent_matches_append_label_box() {
    let (w, h) = text::label_extent("math.add", 12.0);
    assert!(w > 32.0);
    assert!(h >= 16.0);
    assert_eq!(text::label_extent("  ", 12.0), (0.0, 0.0));
}

#[test]
fn a_code_line_keeps_its_indentation_for_ink_and_caret() {
    install_repository_assets();
    let px = 14.0;
    let space = text::label_advance(" ", px);
    assert!(space > 0.0);
    let flat = text::label_byte_world_x("\"a\"", 0, 10.0, px);
    let indented = text::label_byte_world_x("    \"a\"", 4, 10.0, px);
    assert!((indented - flat - 4.0 * space).abs() < space * 0.25, "flat {flat} indented {indented}");
    assert!((text::label_byte_world_x("    \"a\"", 2, 10.0, px) - 10.0 - 2.0 * space).abs() < 1e-9);
    let inked = |line: &str| {
        let mut scene = Scene::new();
        text::append_label_tspans(&mut scene, line, &[(0, line.len(), theme::default_icon_fg())], Point::new(10.0, 40.0), px, theme::default_icon_bg());
        scene.path_count()
    };
    assert_eq!(inked("    \"a\""), inked("\"a\""));
    assert_eq!(inked("    "), 0);
}
