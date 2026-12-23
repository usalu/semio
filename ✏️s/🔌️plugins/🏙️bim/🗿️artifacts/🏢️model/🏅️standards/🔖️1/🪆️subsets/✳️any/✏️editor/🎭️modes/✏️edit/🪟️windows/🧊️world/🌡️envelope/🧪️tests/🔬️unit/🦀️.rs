use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_modify::render::envelope;
use semio_s_artifact_bim_model_modify::render::envelope::Mode;
use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::energy_envelope::{Boundary, EnvelopeSurface, SurfaceKind};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{World3dAnnotation, World3dColorRamp, World3dScalarDomain, World3dText};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_modify::render::envelope::Part;
#[allow(unused_imports)]
use semio_plugin::{DslValue, World3dAnnotationLayer, World3dScalarField, World3dScalarRange, WORLD3D_ANNOTATIONS_MAX};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::envelope::{instance, marker};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::envelope::{mode, overlay, legend, surface_text};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, BIM_EXAMPLE_TEXT};
use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::energy_envelope::EnvelopeSpace;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference;
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::opening_frames::Vec3;

fn corner(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3 { x, y, z }
}

fn surface(id: &str, kind: SurfaceKind, boundary: Boundary, u_value: Option<f64>, polygon: Vec<Vec3>) -> EnvelopeSurface {
    EnvelopeSurface { id: id.into(), kind, boundary, u_value, area: 12.0, gross_area: 12.0, polygon, ..EnvelopeSurface::default() }
}

fn model() -> (ModelSnapshot, ModelInference) {
    let snapshot = parse_dsl(BIM_EXAMPLE_TEXT).expect("the committed demo parses");
    let mut inference = with_inference(None, &snapshot, Clone::clone);
    let wall = vec![corner(0.0, 0.0, 0.0), corner(4.0, 0.0, 0.0), corner(4.0, 0.0, 3.0), corner(0.0, 0.0, 3.0)];
    let floor = vec![corner(0.0, 0.0, 0.0), corner(0.0, 3.0, 0.0), corner(4.0, 3.0, 0.0), corner(4.0, 0.0, 0.0)];
    let space = EnvelopeSpace {
        space: "sp-office".into(),
        storey: "st-ground".into(),
        conditioned: true,
        surfaces: vec![surface("sp-office/w1", SurfaceKind::Wall, Boundary::Exterior, Some(0.3), wall), surface("sp-office/f1", SurfaceKind::Floor, Boundary::Ground, None, floor)],
        ..EnvelopeSpace::default()
    };
    inference.energy_envelopes.insert("sp-office".into(), space);
    (snapshot, inference)
}

fn on(mode: &str) -> BimWorldWindowConfig {
    BimWorldWindowConfig { energy_overlay: true, energy_mode: mode.into(), ..BimWorldWindowConfig::default() }
}

#[semio_framework_async_macros::async_test]
async fn the_overlay_is_off_by_default_and_without_conditioned_surfaces() {
    let (snapshot, inference) = model();
    assert!(overlay(&snapshot, &inference, &BimWorldWindowConfig::default()).is_none());
    let mut bare = inference.clone();
    bare.energy_envelopes.clear();
    assert!(overlay(&snapshot, &bare, &on("u_value")).is_none());
    let mut idle = inference.clone();
    idle.energy_envelopes.get_mut("sp-office").expect("space").conditioned = false;
    assert!(overlay(&snapshot, &idle, &on("u_value")).is_none(), "an unconditioned space has no overlay");
}

#[semio_framework_async_macros::async_test]
async fn by_u_value_the_overlay_is_one_mesh_painted_by_the_framework_heatmap_with_its_legend() {
    let (snapshot, inference) = model();
    let overlay = overlay(&snapshot, &inference, &on("u_value")).expect("an overlay");
    assert_eq!((overlay.meshes.len(), overlay.instances.len()), (1, 1));
    let field = overlay.scalar_field.expect("the heatmap");
    assert_eq!((field.mesh_id.as_str(), field.domain, field.ramp), ("bim-energy-envelope/0", World3dScalarDomain::Face, World3dColorRamp::Coolwarm));
    assert_eq!((field.range.min, field.range.max, field.legend.ticks, field.legend.unit.as_deref()), (0.0, 2.0, 5, Some("W/(m²·K)")));
    assert_eq!(field.values, [Some(0.3), Some(0.3), None, None], "two triangles for the wall, two for the floor without a U-value");
    assert!(field.legend.title.en.contains("U-value") && field.legend.title.de.contains("U-Wert"));
    assert_eq!(field.color_of(None), envelope::NEUTRAL, "the heatmap and the vertex colours agree on the neutral grey");
}

#[semio_framework_async_macros::async_test]
async fn by_boundary_the_vertex_colours_decide_and_there_is_no_heatmap() {
    let (snapshot, inference) = model();
    let overlay = overlay(&snapshot, &inference, &on("boundary")).expect("an overlay");
    assert!(overlay.scalar_field.is_none());
    let layer = overlay.annotations.expect("markers");
    assert!(layer.title.as_ref().is_some_and(|title| title.en.contains("boundary") && title.de.contains("Randbedingung")));
    let (snapshot, inference) = model();
    let parts = semio_s_artifact_bim_model_modify::render::envelope::parts(&snapshot, &inference, &|_| true);
    let mesh = semio_s_artifact_bim_model_modify::render::envelope::mesh_of(&parts, Mode::Boundary);
    let [r, g, b] = semio_s_artifact_bim_model_modify::render::envelope::boundary_rgb(Boundary::Exterior);
    assert_eq!(mesh.colors[..3], [f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0]);
}

#[semio_framework_async_macros::async_test]
async fn every_surface_has_a_marker_that_names_id_kind_boundary_area_and_u_value_in_both_languages() {
    let (snapshot, inference) = model();
    let layer = overlay(&snapshot, &inference, &on("u_value")).and_then(|overlay| overlay.annotations).expect("markers");
    assert_eq!(layer.items.len(), 2);
    let texts: Vec<(&str, &World3dText)> = layer.items.iter().filter_map(|item| if let World3dAnnotation::Marker(marker) = item { Some((marker.id.as_str(), &marker.text)) } else { None }).collect();
    assert_eq!(texts.len(), 2);
    let (wall, floor) = (texts[0].1, texts[1].1);
    assert_eq!(wall.en, "sp-office/w1: Wall, Exterior, 12.00 m², U 0.30 W/(m²·K)");
    assert_eq!(wall.de, "sp-office/w1: Wand, Außen, 12,00 m², U 0,30 W/(m²·K)");
    assert_eq!(floor.en, "sp-office/f1: Floor, Ground, 12.00 m², no U-value");
    assert_eq!(floor.de, "sp-office/f1: Boden, Erdreich, 12,00 m², kein U-Wert");
    assert!(layer.validate().is_ok());
}

#[semio_framework_async_macros::async_test]
async fn the_marker_sits_at_the_world_position_of_the_centre_of_the_polygon() {
    let (snapshot, inference) = model();
    let layer = overlay(&snapshot, &inference, &on("u_value")).and_then(|overlay| overlay.annotations).expect("markers");
    let World3dAnnotation::Marker(first) = &layer.items[0] else { panic!("a marker") };
    let parts = semio_s_artifact_bim_model_modify::render::envelope::parts(&snapshot, &inference, &|_| true);
    assert_eq!(first.position, envelope::to_world(parts[0].placement, [2.0, 0.0, 1.5]));
}

#[semio_framework_async_macros::async_test]
async fn a_hidden_or_not_isolated_storey_drops_its_surfaces_and_the_instances_are_not_pickable() {
    let (snapshot, inference) = model();
    let hidden = BimWorldWindowConfig { hidden_storeys: vec!["st-ground".into()], ..on("u_value") };
    assert!(overlay(&snapshot, &inference, &hidden).is_none());
    let isolated = BimWorldWindowConfig { isolated_storey: "st-first".into(), ..on("u_value") };
    assert!(overlay(&snapshot, &inference, &isolated).is_none());
    let here = BimWorldWindowConfig { isolated_storey: "st-ground".into(), ..on("u_value") };
    let overlay = overlay(&snapshot, &inference, &here).expect("the isolated storey itself stays");
    let text = semio_framework_pack_json::to_json_string(&overlay.instances);
    assert!(text.contains("bim-energy-envelope/0") && !text.contains("interactionId"), "{text}");
}

#[semio_framework_async_macros::async_test]
async fn the_surfaces_of_a_hidden_or_not_isolated_element_are_left_out() {
    let (snapshot, mut inference) = model();
    let surfaces = &mut inference.energy_envelopes.get_mut("sp-office").expect("space").surfaces;
    surfaces[0].element = "w-south".into();
    surfaces[1].element = "w-east".into();
    let marked = |config: BimWorldWindowConfig| overlay(&snapshot, &inference, &config).and_then(|overlay| overlay.annotations).map_or(0, |layer| layer.items.len());
    assert_eq!(marked(on("u_value")), 2);
    assert_eq!(marked(BimWorldWindowConfig { hidden_elements: vec!["w-south".into()], ..on("u_value") }), 1);
    assert_eq!(marked(BimWorldWindowConfig { isolated_elements: vec!["w-east".into()], ..on("u_value") }), 1);
    assert_eq!(marked(BimWorldWindowConfig { hidden_elements: vec!["w-south".into(), "w-east".into()], ..on("u_value") }), 0);
}

#[semio_framework_async_macros::async_test]
async fn the_overlay_mesh_is_built_once_per_revision_and_overlay_settings() {
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::{scene, scene_cached, MeshCache};
    let (snapshot, inference) = model();
    let mut cache = MeshCache::default();
    let one = ["w-south".to_string()];
    let moved = BimWorldWindowConfig { framed: true, section_enabled: true, ..on("u_value") };
    let mut built = |config: &BimWorldWindowConfig, hover: &[String], revision: u8| {
        let (cached, _) = scene_cached(&snapshot, &inference, config, &[], hover, 1, &Default::default(), Some([revision; 32]), &mut cache).expect("cached");
        let mut meshes: Vec<serde_json::Value> = serde_json::from_str(&cached.meshes_json).expect("meshes");
        for mesh in &mut meshes {
            let entry = mesh.as_object_mut().expect("an entry");
            let key = entry.remove("content").expect("a content key");
            entry.insert("data".into(), serde_json::from_str(cache.text(key.as_str().expect("text")).expect("held")).expect("mesh data"));
        }
        let uncached: Vec<serde_json::Value> = serde_json::from_str(&scene(&snapshot, &inference, config, &[], hover, 1).meshes_json).expect("meshes");
        assert_eq!(meshes, uncached);
        cache.census().overlays
    };
    assert_eq!(built(&on("u_value"), &[], 1), 1);
    assert_eq!(built(&on("u_value"), &one, 1), 1, "hover");
    assert_eq!(built(&moved, &[], 1), 1, "camera and section plane");
    assert_eq!(built(&on("boundary"), &[], 1), 2, "another mode");
    assert_eq!(built(&on("u_value"), &[], 1), 2, "the first mode is still held");
    assert_eq!(built(&on("u_value"), &[], 2), 3, "a new revision");
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_mode_key_falls_back_to_the_u_value_and_no_text_keeps_a_placeholder() {
    assert_eq!(mode(&on("hatch")), Mode::UValue);
    assert_eq!((mode(&on("boundary")), mode(&BimWorldWindowConfig::default())), (Mode::Boundary, Mode::UValue));
    for mode in Mode::ALL {
        let text = legend(mode);
        assert!(!text.en.contains('{') && !text.de.contains('{'), "{text:?}");
    }
    assert_eq!(legend(Mode::UValue).de, "Hülle nach U-Wert in W/(m²·K): 0,00 blau, 1,00 grau, 2,00 und mehr rot; grau: kein U-Wert");
}

#[semio_framework_async_macros::async_test]
async fn the_world_scene_gains_the_overlay_only_while_the_setting_is_on_and_still_renders() {
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world;
    let (snapshot, inference) = model();
    let off = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::scene(&snapshot, &inference, &BimWorldWindowConfig::default(), &[], &[], 1);
    assert!(!off.meshes_json.contains("bim-energy-envelope") && off.annotations.is_none() && off.scalar_field.is_none());
    let scene = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::scene(&snapshot, &inference, &on("u_value"), &[], &[], 1);
    assert!(scene.meshes_json.contains("bim-energy-envelope/0") && scene.instances_json.contains("bim-energy-envelope/0"));
    assert!(scene.instances_json.contains("w-south"), "the model itself is still drawn");
    assert!(scene.annotations.is_some() && scene.scalar_field.is_some());
    let boundary = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::scene(&snapshot, &inference, &on("boundary"), &[], &[], 1);
    assert!(boundary.annotations.is_some() && boundary.scalar_field.is_none());
    for config in [on("u_value"), on("boundary")] {
        assert!(world::render(&snapshot, &inference, &config, &[], &[], 1, semio_plugin::Locale::En).is_ok(), "the scene with the overlay is a valid surface");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_hover_names_the_construction_that_gives_the_surface_its_layers() {
    let wall = EnvelopeSurface { construction: "wt-300".into(), adjacent: "sp-hall".into(), ..surface("sp-office/w2", SurfaceKind::Wall, Boundary::Adjacent, Some(0.5), Vec::new()) };
    assert_eq!(surface_text(&BimLabels::NATIVE_EN, false, &wall), "sp-office/w2: Wall wt-300, Adjacent space sp-hall, 12.00 m², U 0.50 W/(m²·K)");
    assert_eq!(surface_text(&BimLabels::NATIVE_DE, true, &wall), "sp-office/w2: Wand wt-300, Angrenzender Raum sp-hall, 12,00 m², U 0,50 W/(m²·K)");
}
