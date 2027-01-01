use semio_renderer_wgpu_contracts::framework_widget_context;
use semio_renderer_wgpu_scene_state::SceneChromeLabels;
use std::collections::HashMap;
use super::{IconRenderRequestFields, IconRenderStatus, icon_render_badge_label, icon_render_badge_layout, icon_render_camera_json, icon_render_content_frame, icon_render_environment_json, icon_render_footer_layout, icon_render_frame, icon_render_shadow_profile, icon_render_status, icon_render_status_message, icon_render_subject_status, paint_icon_render_chrome, render_icon_render_status, with_icon_render_mask};
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_theme::geometry::Rect;
use semio_ui_text::TextFace;
use semio_ui_theme::Theme;

#[test]
fn icon_status_matches_the_shared_host_lifecycle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️IconRenderHost/🧪️tests/🧫️fixtures/🏷️status/🔣️.json")).unwrap();
    let pack = &fixture["locales"][0];
    let labels = SceneChromeLabels::english().icon_render;
    for sample in fixture["cases"].as_array().unwrap() {
        let message = if sample["request"] == false { Some(labels.empty_scene) } else { icon_render_status_message(icon_render_status(sample["resident"].as_bool().unwrap(), sample["faulted"].as_bool().unwrap() || sample["assetMiss"].as_bool().unwrap()), labels) };
        assert_eq!(message, pack["labels"][sample["state"].as_str().unwrap()].as_str(), "{} {}", pack["locale"], sample["state"]);
    }
}

#[test]
fn a_refused_icon_subject_leaves_rendering_without_faulting_the_world_snapshot() {
    let mut state = infinite_world::world::World3dState::new("icon-status-test".into(), "icon-status-controller".into());
    let url = "/mesh/refused.glb";
    let id = semio_plugin::world3d_mesh_id_from_url(url);
    assert_eq!(icon_render_subject_status(&state, &id, url), IconRenderStatus::Rendering);
    infinite_world::world::mark_world3d_asset_miss(&mut state.assets, url);
    assert_eq!(state.snapshot_fault(), None);
    assert_eq!(icon_render_subject_status(&state, &id, url), IconRenderStatus::Failed);
    assert_eq!(icon_render_subject_status(&state, "other", "/mesh/other.glb"), IconRenderStatus::Rendering);
}

#[test]
fn icon_frame_geometry_matches_the_actual_react_host() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️IconRenderHost/🧪️tests/🧫️fixtures/🖼️frame-presentation/🔣️.json")).unwrap();
    let mut atlas = semio_ui_text::FontAtlas::shaped_default();
    let theme = Theme::default();
    for sample in fixture["cases"].as_array().unwrap() {
        let bounds = Rect::new(0.0, 0.0, sample["container"][0].as_f64().unwrap() as f32, sample["container"][1].as_f64().unwrap() as f32);
        let footer = icon_render_footer_layout(bounds, sample["footer"].as_str(), &mut atlas, theme.font_size_small);
        let frame = icon_render_frame(bounds, sample["width"].as_f64().unwrap(), sample["height"].as_f64().unwrap(), footer.0);
        let content = icon_render_content_frame(frame, theme.stroke_hairline);
        let expected = &sample["expected"];
        let shape = sample["shape"].as_str().unwrap();
        let label = icon_render_badge_label(sample["width"].as_f64().unwrap(), sample["height"].as_f64().unwrap());
        let inline: ui_contract::FlowInline = serde_json::from_value(sample["direction"].clone()).unwrap();
        let badge = icon_render_badge_layout(content, &label, shape, inline, &mut atlas, &theme);
        let sides = badge.rule.map_or([0, 0], |rule| if rule.x == badge.bounds.x { [0, 1] } else { [1, 0] });
        assert_eq!(serde_json::json!([1, sides[0], 0, sides[1]]), sample["expected"]["badge"]["border"], "{} rules", sample["id"]);
        let close = |actual: f32, expected: &serde_json::Value| (f64::from(actual) - expected.as_f64().unwrap()).abs() < fixture["tolerance"].as_f64().unwrap();
        assert_eq!(serde_json::json!([label]), expected["badge"]["lines"], "{}", sample["id"]);
        assert_eq!(badge.label != label, expected["badge"]["truncated"].as_bool().unwrap(), "{} truncation of {}", sample["id"], badge.label);
        assert!(close(badge.text.w, &expected["badge"]["textWidth"]), "{} label width {}", sample["id"], badge.text.w);
        assert!(close(theme.font_size_tiny, &expected["badge"]["fontSize"]) && close(badge.text.h, &expected["badge"]["lineHeight"]) && close(theme.padding_standard, &expected["badge"]["paddingX"]));
        assert!(close(theme.stroke_hairline, &expected["border"]));
        for (axis, value) in [badge.bounds.x, badge.bounds.y, badge.bounds.w, badge.bounds.h].into_iter().enumerate() {
            assert!(close(value, &expected["badge"]["bounds"][axis]), "{} badge[{axis}] {value}", sample["id"]);
        }
        for (field, actual) in [("frame", frame), ("content", content)] {
            for (axis, value) in [actual.x, actual.y, actual.w, actual.h].into_iter().enumerate() {
                assert!((f64::from(value) - sample["expected"][field][axis].as_f64().unwrap()).abs() < fixture["tolerance"].as_f64().unwrap(), "{} {field}[{axis}]", sample["id"]);
            }
        }
        assert_eq!(footer.0, sample["expected"]["footer"].as_array().map_or(0.0, |rect| rect[3].as_f64().unwrap() as f32));
    }
}

#[test]
fn icon_camera_matches_the_shared_three_projection_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️icon-render-camera/🔣️.json")).unwrap();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    for sample in fixture["cases"].as_array().unwrap() {
        let request: IconRenderRequestFields = serde_json::from_value(sample["request"].clone()).unwrap();
        let minimum: [f32; 3] = serde_json::from_value(sample["model"]["minimum"].clone()).unwrap();
        let maximum: [f32; 3] = serde_json::from_value(sample["model"]["maximum"].clone()).unwrap();
        let width = sample["preview"]["width"].as_f64().unwrap();
        let height = sample["preview"]["height"].as_f64().unwrap();
        let actual = match sample["model"]["vertices"].as_array() {
            None => icon_render_camera_json(&request, Some((minimum, maximum)), width / request.width),
            Some(vertices) => {
                let model = super::icon_render_model(&request);
                let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                for vertex in vertices {
                    let [x, y, z]: [f32; 3] = serde_json::from_value(vertex.clone()).unwrap();
                    let world = model.transform_point_m(ui_scene::math::Vec3 { x, y, z });
                    for (axis, value) in [world.x, world.y, world.z].into_iter().enumerate() {
                        low[axis] = low[axis].min(f64::from(value));
                        high[axis] = high[axis].max(f64::from(value));
                    }
                }
                super::icon_render_pose_json(&super::icon_render_fitted_pose(&request, Some((low, high))), width / request.width)
            }
        };
        let actual: serde_json::Value = serde_json::from_str(&actual).unwrap();
        let expected = &sample["expected"];
        for field in ["position", "target"] {
            for axis in 0..3 {
                assert!((actual[field][axis].as_f64().unwrap() - expected[field][axis].as_f64().unwrap()).abs() < tolerance, "{} {field}[{axis}]: {actual}", sample["id"]);
            }
        }
        assert!((actual["zoom"].as_f64().unwrap() - expected["previewZoom"].as_f64().unwrap()).abs() < tolerance, "{} zoom", sample["id"]);
        assert!((actual["fov"].as_f64().unwrap() - expected["effectiveFov"].as_f64().unwrap()).abs() < tolerance, "{} fov", sample["id"]);
        assert_eq!(actual["projectionFrame"], "preserveCamera");
        let spec: semio_ui_viewport::Viewport3dProjectionSpec = serde_json::from_value(actual["projection"].clone()).unwrap();
        let vector = |field: &str| ui_scene::math::Vec3::new(actual[field][0].as_f64().unwrap() as f32, actual[field][1].as_f64().unwrap() as f32, actual[field][2].as_f64().unwrap() as f32);
        let camera = semio_ui_scene_camera::Camera3d { position: vector("position"), target: vector("target"), up: vector("up"), zoom: actual["zoom"].as_f64().unwrap() as f32, ..Default::default() };
        let matrix = semio_ui_scene_camera::projection_spec_view_proj(&camera, spec, width as f32, height as f32);
        let centre = semio_ui_scene_camera::projection_spec_project_point(matrix, spec, camera.target, width as f32, height as f32).unwrap();
        assert!((f64::from(centre[0]) - width / 2.0).abs() < 0.001 && (f64::from(centre[1]) - height / 2.0).abs() < 0.001, "{} centred target", sample["id"]);
        if sample["request"]["camera"]["projection"] == "orthographic" {
            let next = semio_ui_scene_camera::projection_spec_project_point(matrix, spec, ui_scene::math::Vec3::new(camera.target.x + 1.0, camera.target.y, camera.target.z), width as f32, height as f32).unwrap();
            assert!((f64::from(next[0] - centre[0]) - expected["previewZoom"].as_f64().unwrap()).abs() < 0.001, "{} preview scaling", sample["id"]);
        }
    }
}

/// 🖼️ Rectangle: hairline emphasized frame, a window chip with the dimensions only, ruled on its block-start and inline-start side.
#[test]
fn a_rectangle_shot_has_a_hairline_frame_and_a_dimensions_chip() {
    let request: IconRenderRequestFields = serde_json::from_str(r#"{"assetUrl":"mesh://x","format":"png","camera":{"position":[0,0,5],"target":[0,0,0]},"width":64.0,"height":64.0,"shape":"rectangle"}"#).unwrap();
    let frame = Rect::new(20.0, 20.0, 160.0, 160.0);
    let mut draw = semio_ui_draw_contract::DrawList::default();
    let mut atlas = semio_ui_text::FontAtlas::builtin();
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let mut scroll = HashMap::new();
    let mut collapsed = HashMap::new();
    let mut selects = HashMap::new();
    let badge = icon_render_badge_layout(icon_render_content_frame(frame, theme.stroke_hairline), &icon_render_badge_label(64.0, 64.0), "rectangle", ui_contract::FlowInline::Ltr, &mut atlas, &theme);
    assert_eq!(badge.label, "64×64", "the chip names no shape");
    {
        let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
        paint_icon_render_chrome(&mut ctx, Rect::new(0.0, 0.0, 200.0, 200.0), frame, &request, "rectangle", ui_contract::FlowInline::Ltr, None);
    }
    let instances: Vec<_> = draw.layers.iter().flat_map(|layer| &layer.ui_instances).collect();
    let painted = |rect: [f32; 4], color: semio_ui_theme::Rgba| instances.iter().any(|instance| instance.rect == rect && instance.color == [color.r, color.g, color.b, color.a]);
    let hair = theme.stroke_hairline;
    assert_eq!(hair, 1.0);
    for edge in [[20.0, 20.0, 160.0, hair], [20.0, 180.0 - hair, 160.0, hair], [20.0, 20.0, hair, 160.0], [180.0 - hair, 20.0, hair, 160.0]] {
        assert!(painted(edge, theme.border_emphasized), "frame edge {edge:?}");
    }
    let chip = badge.bounds;
    assert!(painted([chip.x, chip.y, chip.w, hair], theme.border_normal), "block-start rule");
    assert!(painted([chip.x, chip.y + hair, hair, chip.h - hair], theme.border_normal), "inline-start rule");
    assert_eq!((chip.x + chip.w, chip.y + chip.h), (179.0, 179.0), "bottom right corner of the content");
    assert_eq!(draw.glass_regions.len(), 1);
    let glass = draw.glass_regions.get(0).unwrap();
    let style = theme.chip_glass(semio_ui_theme::Level::Window);
    assert_eq!((glass.rect, glass.tint, glass.alpha, glass.blur_px), ([chip.x, chip.y, chip.w, chip.h], style.tint, style.alpha, style.blur_px));
    let text = [theme.text.r, theme.text.g, theme.text.b, theme.text.a];
    assert_eq!(instances.iter().filter(|instance| instance.color == text).count(), badge.label.chars().count(), "one glyph per character in the foreground ink");
}

#[test]
fn an_ellipse_shot_border_follows_both_ellipse_perimeters() {
    let request: IconRenderRequestFields = serde_json::from_str(r#"{"assetUrl":"mesh://x","format":"png","camera":{"position":[0,0,5],"target":[0,0,0]},"width":256,"height":128,"shape":"ellipse"}"#).unwrap();
    let frame = Rect::new(0.0, 50.0, 400.0, 200.0);
    let mut draw = semio_ui_draw_contract::DrawList::default();
    let mut atlas = semio_ui_text::FontAtlas::builtin();
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let mut scroll = HashMap::new();
    let mut collapsed = HashMap::new();
    let mut selects = HashMap::new();
    let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
    paint_icon_render_chrome(&mut ctx, Rect::new(0.0, 0.0, 400.0, 300.0), frame, &request, "ellipse", ui_contract::FlowInline::Ltr, None);
    let instances: Vec<_> = draw.layers.iter().flat_map(|layer| &layer.ui_instances).collect();
    for instance in &instances {
        assert_eq!(instance.clip_ellipse, [1.0, 51.0, 398.0, 198.0], "chip rule and glyphs share the content ellipse");
    }
    let rule = [theme.border_normal.r, theme.border_normal.g, theme.border_normal.b, theme.border_normal.a];
    let rules: Vec<_> = instances.iter().filter(|instance| instance.color == rule).map(|instance| instance.rect).collect();
    assert_eq!(rules.len(), 1, "an ellipse chip has only its block-start rule");
    assert_eq!((rules[0][0], rules[0][2], rules[0][3]), (1.0, 398.0, 1.0));
    let glass = draw.glass_regions.get(0).unwrap();
    let clip = draw.layers[glass.layer_index].clip.as_ref().expect("the chip glass is clipped by the ellipse");
    assert!(clip.scissors.iter().count() > 1);
    for band in clip.scissors.iter() {
        let y = (band.y as f32 + 0.5 - 150.0) / 99.0;
        for x in [band.x as f32, (band.x + band.w) as f32] {
            assert!(((x - 200.0) / 199.0).powi(2) + y * y < 1.02, "glass row {band:?} leaves the content ellipse");
        }
    }
    let vertices: Vec<_> = draw.layers.iter().flat_map(|layer| &layer.vector_vertices).collect();
    assert_eq!(vertices.len(), 128 * 6);
    for vertex in vertices {
        let x = vertex.position[0] - 200.0;
        let y = vertex.position[1] - 150.0;
        let outer = (x / 200.0).powi(2) + (y / 100.0).powi(2);
        let inner = (x / 199.0).powi(2) + (y / 99.0).powi(2);
        assert!((outer - 1.0).abs() < 1e-5 || (inner - 1.0).abs() < 1e-5, "only the hairline elliptical ring is painted");
    }
}

#[test]
fn rectangular_icon_foreground_clips_to_its_content_and_restores_the_parent() {
    let mut draw = semio_ui_draw_contract::DrawList::default();
    let parent = Rect::new(190.0, 0.0, 15.0, 300.0);
    draw.push_scissor(parent);
    let mut atlas = semio_ui_text::FontAtlas::builtin();
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let mut scroll = HashMap::new();
    let mut collapsed = HashMap::new();
    let mut selects = HashMap::new();
    let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
    with_icon_render_mask(&mut ctx, Rect::new(183.25, 2.0, 33.5, 296.0), "rectangle", |ctx| ctx.draw.push_solid([0.0, 0.0, 400.0, 300.0], theme.text));
    let layer = draw.layers.iter().find(|layer| !layer.ui_instances.is_empty()).unwrap();
    let clip = layer.scissor.unwrap();
    assert_eq!((clip.x, clip.y, clip.w, clip.h), (190, 2, 15, 296));
    assert_eq!(layer.ui_instances[0].clip_ellipse, [0.0; 4]);
    let restored = draw.layers.last().unwrap().scissor.unwrap();
    assert_eq!((restored.x, restored.y, restored.w, restored.h), (190, 0, 15, 300));
}

/// ⚖️ Law: the three states React's `IconRenderHost` shows — error, ready, and `ui.host.rendering`
/// while the shot is still being produced (`🖼️IconRenderHost/🟦️.tsx:55-61`) — must all exist here.
/// The wgpu twin used to have ONE: an empty shot frame for the whole fetch, and forever on a miss.
#[test]
fn icon_render_status_reports_rendering_until_the_subject_mesh_is_resident() {
    assert_eq!(icon_render_status(false, false), IconRenderStatus::Rendering, "no lease and no fault is React's `Rendering…`");
    assert_eq!(icon_render_status(true, false), IconRenderStatus::Ready, "a published lease means the frame draws real geometry");
    assert_eq!(icon_render_status(false, true), IconRenderStatus::Failed, "a recorded fault with no lease is React's error arm");
    assert_eq!(icon_render_status(true, true), IconRenderStatus::Ready, "residency wins: the shot IS on screen whatever else faulted");
}

#[test]
fn icon_render_maps_the_shared_lighting_fixture_to_the_world_environment() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../♾️infinite/🌍️world/🧪️tests/🧫️fixtures/🌞️scene-lighting/🔣️.json")).unwrap();
    let request: IconRenderRequestFields = serde_json::from_value(fixture["iconRenderRequest"].clone()).unwrap();
    let environment: serde_json::Value = serde_json::from_str(&icon_render_environment_json(&request)).unwrap();
    assert_eq!(environment["ambient"], fixture["worldEnvironment"]["ambient"]);
    assert_eq!(environment["sun"]["enabled"], fixture["worldEnvironment"]["sun"]["enabled"]);
    assert_eq!(environment["sun"]["color"], fixture["worldEnvironment"]["sun"]["color"]);
    for field in ["azimuth", "elevation", "intensity"] {
        assert_eq!(environment["sun"][field].as_f64(), fixture["worldEnvironment"]["sun"][field].as_f64(), "sun.{field} carries the fixture's numeric value");
    }
    assert_eq!(environment["shadow"], serde_json::json!({ "enabled": true, "opacity": 0.65, "softness": 0.2 }));
    for (field, value) in fixture["worldEnvironment"]["material"].as_object().expect("the lit material") {
        assert_eq!(&environment["material"][field], value, "material.{field} carries the fixture's lighting value");
    }
    let outline: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️IconRenderHost/🧪️tests/🧫️fixtures/📤️svg-export/🔣️.json")).unwrap();
    assert_eq!(environment["material"]["stroke"], outline["material"]["stroke"], "an icon outline defaults to React's own stroke");
}

#[test]
fn icon_render_keeps_missing_shadow_settings_absent() {
    let request: IconRenderRequestFields = serde_json::from_str(r#"{"assetUrl":"mesh://x","format":"png","camera":{"position":[0,0,5],"target":[0,0,0]},"width":64,"height":64,"shadowEnabled":true}"#).unwrap();
    let environment: serde_json::Value = serde_json::from_str(&icon_render_environment_json(&request)).unwrap();
    assert_eq!(environment["shadow"], serde_json::json!({ "enabled": true }));
}

#[test]
fn icon_render_profile_matches_react_png_shadows_and_svg_face_lighting() {
    let request = |format: &str, material: serde_json::Value| {
        serde_json::from_value::<IconRenderRequestFields>(serde_json::json!({
            "assetUrl": "mesh://x",
            "format": format,
            "camera": { "position": [0, 0, 5], "target": [0, 0, 0] },
            "width": 64,
            "height": 64,
            "material": material,
        }))
        .unwrap()
    };
    let material = serde_json::json!({ "color": "#ffffff" });
    assert_eq!(icon_render_shadow_profile(&request("png", material.clone())), infinite_world::world::World3dShadowProfile::IconPng);
    assert_eq!(icon_render_shadow_profile(&request("png", serde_json::Value::Null)), infinite_world::world::World3dShadowProfile::Unshadowed);
    assert_eq!(icon_render_shadow_profile(&request("svg", material)), infinite_world::world::World3dShadowProfile::IconSvg);
}

/// 🖼️ The status line is centred INSIDE the shot frame, like React's text inside `IconShotFrame`.
#[test]
fn icon_render_status_line_paints_inside_the_frame() {
    let bounds = Rect::new(0.0, 0.0, 200.0, 200.0);
    let frame = Rect::new(20.0, 20.0, 160.0, 160.0);
    let mut draw = semio_ui_draw_contract::DrawList::default();
    let mut atlas = semio_ui_text::FontAtlas::builtin();
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let mut scroll = HashMap::new();
    let mut collapsed = HashMap::new();
    let mut selects = HashMap::new();
    {
        let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
        render_icon_render_status(&mut ctx, frame, SceneChromeLabels::english().icon_render.rendering, theme.text_muted);
    }
    let glyphs: Vec<[f32; 4]> = draw.layers.iter().flat_map(|layer| layer.ui_instances.iter()).map(|instance| instance.rect).collect();
    assert!(!glyphs.is_empty(), "the rendering status line must paint glyphs");
    for rect in &glyphs {
        assert!(rect[0] >= frame.x - 1.0 && rect[0] <= frame.x + frame.w, "status glyph {rect:?} left the shot frame {frame:?}");
        assert!(rect[1] >= frame.y - 1.0 && rect[1] <= frame.y + frame.h, "status glyph {rect:?} left the shot frame {frame:?}");
    }
    let _ = bounds;
}

#[test]
fn icon_subject_transform_matches_neutral_fixture() {
    use ui_scene::math::Mat4Math;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️icon-transform/🔣️.json")).expect("transform fixture");
    for case in fixture["cases"].as_array().expect("transform cases") {
        let request: IconRenderRequestFields = serde_json::from_value(serde_json::json!({"assetUrl":"probe.glb","format":"svg","width":256,"height":256,"camera":{"position":[10,10,10],"target":[0,0,0]},"transform":case["transform"]})).expect("request");
        let scene = super::icon_render_world_scene(&request, "probe.glb", "probe", None, 1.0);
        let instances: serde_json::Value = serde_json::from_str(&scene.instances_json).expect("world instances");
        for field in ["position", "rotation", "scale"] {
            let actual: Vec<f32> = serde_json::from_value(instances[0][field].clone()).expect("instance transform");
            let expected: Vec<f32> = serde_json::from_value(case["transform"][field].clone()).expect("fixture transform");
            assert_eq!(actual, expected);
        }
        let model = super::icon_render_model(&request);
        for (local, expected) in case["localPoints"].as_array().expect("local points").iter().zip(case["worldPoints"].as_array().expect("world points")) {
            let local: [f32; 3] = serde_json::from_value(local.clone()).expect("local point");
            let expected: [f32; 3] = serde_json::from_value(expected.clone()).expect("world point");
            let actual = model.transform_point_m(ui_scene::math::Vec3 { x: local[0], y: local[1], z: local[2] });
            for (actual, expected) in [actual.x, actual.y, actual.z].iter().zip(expected) { assert!((actual - expected).abs() < 1e-4, "{}", case["id"]); }
        }
        let minimum = serde_json::from_value(case["localBounds"]["minimum"].clone()).expect("minimum");
        let maximum = serde_json::from_value(case["localBounds"]["maximum"].clone()).expect("maximum");
        let (minimum, maximum) = super::icon_render_subject_bounds(&request, (minimum, maximum));
        for (actual, field) in [(minimum, "minimum"), (maximum, "maximum")] {
            let expected: [f64; 3] = serde_json::from_value(case["worldBounds"][field].clone()).expect("world bounds");
            for (actual, expected) in actual.iter().zip(expected) { assert!((actual - expected).abs() < 1e-4, "{}", case["id"]); }
        }
    }
}

#[test]
fn icon_source_contract_matches_shared_assembly_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️IconRenderHost/🧪️tests/🧫️fixtures/🚚️request/🔣️.json")).unwrap();
    for (index, case) in fixture["assemblyCases"].as_array().unwrap().iter().enumerate() {
        let mut request = serde_json::json!({"format":"svg", "width":256, "height":256, "camera":{"position":[0,-10,0], "target":[0,0,0], "zoom":1}});
        request.as_object_mut().unwrap().extend(case["input"].as_object().unwrap().clone());
        let parsed = serde_json::from_value::<IconRenderRequestFields>(request).ok();
        let accepted = parsed.as_ref().is_some_and(|request| request.validate_sources().is_ok());
        assert_eq!(accepted, case["accept"].as_bool().unwrap(), "assembly case {index}");
        if let Some(expected) = case.get("transformedBounds") {
            let source = &parsed.as_ref().unwrap().sources.as_ref().unwrap()[0];
            let (minimum, maximum) = super::icon_render_transform_bounds(source.transform, ([-1.0; 3], [1.0; 3]));
            assert_eq!(serde_json::json!([minimum, maximum]), *expected);
            let united = super::icon_render_assembly_bounds([(source.transform, ([-1.0; 3], [1.0; 3])), (None, ([-1.0; 3], [1.0; 3]))]).unwrap().unwrap();
            assert_eq!(serde_json::json!([united.0, united.1]), serde_json::json!([[-1,-3,-4],[12,3,4]]));
        }
    }
    assert!(super::icon_render_assembly_bounds([]).unwrap().is_none());
    assert!(super::icon_render_assembly_bounds([(None, ([1.0; 3], [-1.0; 3]))]).is_err());
    let sources: Vec<_> = (0..256).map(|id| serde_json::json!({"id":id.to_string(), "assetUrl":"/same.glb"})).collect();
    let mut request = serde_json::json!({"sources":sources, "format":"svg", "width":256, "height":256, "camera":{"position":[0,-10,0], "target":[0,0,0]}});
    let parsed: IconRenderRequestFields = serde_json::from_value(request.clone()).unwrap();
    assert!(parsed.validate_sources().is_ok());
    assert_eq!(parsed.sources.as_ref().unwrap().iter().map(|source| source.id.clone()).collect::<Vec<_>>(), (0..256).map(|id| id.to_string()).collect::<Vec<_>>());
    let mut invalid: IconRenderRequestFields = serde_json::from_value(request.clone()).unwrap();
    invalid.sources.as_mut().unwrap()[0].opacity = Some(f64::NAN);
    assert!(invalid.validate_sources().is_err());
    invalid.sources.as_mut().unwrap()[0].opacity = None;
    invalid.sources.as_mut().unwrap()[0].transform = Some(super::IconRenderTransformFields { position: [f32::INFINITY, 0.0, 0.0], ..Default::default() });
    assert!(invalid.validate_sources().is_err());
    request["sources"].as_array_mut().unwrap().push(serde_json::json!({"id":"overflow", "assetUrl":"/same.glb"}));
    assert!(serde_json::from_value::<IconRenderRequestFields>(request).unwrap().validate_sources().is_err());
    for asset in ["/single.glb", ""] {
        let request = serde_json::json!({"assetUrl":asset, "format":"svg", "width":256, "height":256, "camera":{"position":[0,-10,0], "target":[0,0,0]}});
        assert_eq!(serde_json::from_value::<IconRenderRequestFields>(request).unwrap().validate_sources().is_ok(), !asset.is_empty());
    }
}

#[test]
fn native_single_asset_transport_refuses_assembly_instead_of_dropping_sources() {
    for sources in [serde_json::json!([]), serde_json::json!([{"id":"one", "assetUrl":"/one.glb"}, {"id":"two", "assetUrl":"/two.glb"}])] {
        let request = serde_json::json!({"sources":sources, "format":"svg", "width":256, "height":256, "camera":{"position":[0,-10,0], "target":[0,0,0]}}).to_string();
        let fault = semio_renderer_wgpu_icon_export::IconExportAssetInput::from_request(std::sync::Arc::new(request)).err();
        assert_eq!(fault.as_deref(), Some("native icon assemblies are not yet supported"));
    }
}

#[test]
fn icon_source_roles_default_to_subject_and_refuse_unknown_values() {
    let source = |role: Option<&str>| {
        let mut value = serde_json::json!({"id":"one", "assetUrl":"/one.glb"});
        if let Some(role) = role { value["role"] = role.into(); }
        serde_json::from_value::<super::IconRenderSourceFields>(value)
    };
    assert!(matches!(source(None).unwrap().role, super::IconRenderSourceRole::Subject));
    assert!(matches!(source(Some("subject")).unwrap().role, super::IconRenderSourceRole::Subject));
    assert!(matches!(source(Some("cutter")).unwrap().role, super::IconRenderSourceRole::Cutter));
    assert!(source(Some("other")).is_err());
}
