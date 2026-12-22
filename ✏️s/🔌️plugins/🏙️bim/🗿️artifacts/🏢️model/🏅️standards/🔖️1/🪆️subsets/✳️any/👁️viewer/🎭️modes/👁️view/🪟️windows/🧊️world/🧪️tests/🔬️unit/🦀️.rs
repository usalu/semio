use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::SurfaceKind;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_tests_5::render::world::{scene, WorldView};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_tests::viewer::bim::terminology::BimViewerLabels;
#[allow(unused_imports)]
use semio_plugin::{scene_surface, world3d_projection_measures, ActionDescriptor, BuiltNode, UiAssemblyResult, WindowKindDefinition, WindowMeasure, WindowOptions};
use semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::{config, measures, definition, WINDOW_KIND_ID, BODY_KEY, render, Marks};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, BIM_EXAMPLE_TEXT};
use semio_s_artifact_bim_model_tests::viewer::bim::terminology::bim_viewer_labels;
use crate::viewer::bim::viewer_action;
use semio_plugin::ViewModel;
use semio_ui_locale::{Locale, Terminology};

fn demo() -> ModelSnapshot {
    parse_dsl(BIM_EXAMPLE_TEXT).expect("the committed demo parses")
}

fn inferred(snapshot: &ModelSnapshot) -> ModelInference {
    semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, snapshot, Clone::clone)
}

fn measures_of(config: &semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::BimViewerWorldWindowConfig, locale: Locale) -> serde_json::Value {
    let labels = bim_viewer_labels(&ViewModel::new(locale, Terminology::Native));
    serde_json::to_value(measures(&demo(), config, labels, viewer_action)).expect("measures serialise")
}

#[test]
fn the_window_is_a_world3d_surface_with_stable_ids() {
    let definition = definition();
    assert_eq!(definition.id, WINDOW_KIND_ID);
    assert_eq!(definition.body_key, BODY_KEY);
    assert!(matches!(definition.surface_kind, SurfaceKind::World3d));
}

#[test]
fn an_empty_and_a_demo_model_render() {
    let empty = ModelSnapshot::default();
    assert!(render(&empty, &inferred(&empty), &config::BimViewerWorldWindowConfig::default(), &Marks::default(), Locale::En).is_ok());
    let model = demo();
    assert!(render(&model, &inferred(&model), &config::BimViewerWorldWindowConfig::default(), &Marks::default(), Locale::En).is_ok());
}

#[test]
fn the_chrome_offers_the_projection_tree_and_one_visibility_toggle_per_storey() {
    let rows = measures_of(&semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::BimViewerWorldWindowConfig::default(), Locale::En);
    let rows = rows.as_array().expect("measures");
    assert_eq!(rows.len(), 2);
    let storeys = &rows[1];
    assert_eq!(storeys["kind"], "group");
    assert_eq!(storeys["label"], "Storeys");
    let toggles = storeys["children"].as_array().expect("storey toggles");
    assert_eq!(toggles.iter().map(|toggle| toggle["label"].as_str().expect("label")).collect::<Vec<_>>(), vec!["Ground", "First"]);
    assert!(toggles.iter().all(|toggle| toggle["pressed"] == true));
    assert_eq!(toggles[0]["onChange"]["action"], "setStoreyVisible");
    assert_eq!(toggles[0]["onChange"]["args"]["storey"], "st-ground");
    assert_eq!(toggles[0]["onChange"]["controllerId"], "s.bim.model@1/*#viewer");
}

#[test]
fn a_hidden_storey_is_an_unpressed_toggle() {
    let rows = measures_of(&semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::BimViewerWorldWindowConfig::default().with_storey_visible("st-first", false), Locale::En);
    let toggles = rows[1]["children"].as_array().expect("storey toggles").clone();
    assert_eq!(toggles.iter().map(|toggle| toggle["pressed"].as_bool().expect("pressed")).collect::<Vec<_>>(), vec![true, false]);
}

#[test]
fn the_chrome_is_localised() {
    assert_eq!(measures_of(&config::BimViewerWorldWindowConfig::default(), Locale::De)[1]["label"], "Geschosse");
    assert_eq!(measures_of(&config::BimViewerWorldWindowConfig::default(), Locale::De)[0]["label"], "Projektion");
}

#[test]
fn every_page_request_reads_one_prepared_scene_until_an_input_of_the_window_changes() {
    use semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::{kept_pages, pages_of, render_pages, render_with_resources, scene_census, with_meshes, SceneKey, SceneOwner};
    let world_pages = |owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, snapshot: &_, inference: &_, config: &_, marks: &_| with_meshes(Some(owner), |meshes| pages_of(snapshot, inference, config, marks, None, meshes, "window"));

    let fixture: serde_json::Value = serde_json::from_str(include_str!("🗃️scene-keys.json")).unwrap();
    let snapshot = demo();
    let inference = inferred(&snapshot);
    let owner = semio_plugin::ArtifactInstanceOperationOwnerHandle::new(Box::new(SceneOwner::default()));
    let requests = semio_plugin::WindowResourceRequests { window_id: "window", body_key: BODY_KEY, requests: &[] };
    for input in fixture["viewer"].as_array().unwrap().iter().map(|input| input.as_str().unwrap()) {
        let render = |changed: bool| {
            let is = |name: &str| changed && input == name;
            let mut config = config::BimViewerWorldWindowConfig::default();
            if is("camera") { config.orbit.zoom = 2.0; }
            if is("projection") { config.projection.fov += 5.0; }
            if is("hiddenStoreys") { config.hidden_storeys = vec!["st-first".to_string()]; }
            if is("framed") { config.framed = true; }
            if is("hiddenElements") { config.hidden_elements = vec!["w-south".to_string()]; }
            if is("isolatedElements") { config.isolated_elements = vec!["w-south".to_string()]; }
            let mut marks = Marks::default();
            if is("selection") { marks.selected = vec!["w-south".to_string()]; }
            if is("hover") { marks.hovered = vec!["w-south".to_string()]; }
            let key = SceneKey::of([if is("revision") { 8 } else { 7 }; 32], &config, &marks);
            let before = scene_census(&owner);
            let pages = kept_pages(Some(&owner), "window", Some(key), || world_pages(&owner, &snapshot, &inference, &config, &marks)).expect("pages");
            let published = render_pages(&pages, Locale::En, &requests).expect("published");
            let uncached = render_with_resources(&snapshot, &inference, &config, &marks, Locale::En, &requests).expect("uncached");
            assert_eq!(format!("{published:?}"), format!("{uncached:?}"), "{input}");
            scene_census(&owner).built - before.built
        };
        render(false);
        for _ in 0..fixture["pageRequests"].as_u64().unwrap() {
            assert_eq!(render(false), 0, "an unchanged window is not rebuilt");
        }
        assert_eq!(render(true), 1, "{input} rebuilds");
        assert_eq!(render(false), 1, "{input} back rebuilds");
    }
}

#[test]
fn selection_and_hover_serialise_no_mesh_again_and_hidden_elements_leave_the_scene() {
    use semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::{mesh_census, pages_of, with_meshes, SceneOwner};

    let (snapshot, inference) = (demo(), inferred(&demo()));
    let owner = semio_plugin::ArtifactInstanceOperationOwnerHandle::new(Box::new(SceneOwner::default()));
    let draw = |config: &config::BimViewerWorldWindowConfig, marks: &Marks| with_meshes(Some(&owner), |meshes| pages_of(&snapshot, &inference, config, marks, Some([1; 32]), meshes, "window")).expect("pages");
    let plain = config::BimViewerWorldWindowConfig::default();
    draw(&plain, &Marks::default());
    let first = mesh_census(&owner);
    assert!(first.built > 0);
    draw(&plain, &Marks { selected: vec!["w-south".into()], hovered: vec!["w-north".into()] });
    assert_eq!(mesh_census(&owner).built, first.built);
    draw(&config::BimViewerWorldWindowConfig { hidden_elements: vec!["w-south".into()], ..plain.clone() }, &Marks::default());
    assert_eq!(mesh_census(&owner).built, first.built);
    assert_eq!(mesh_census(&owner).reused, first.built * 2 - 1, "the hidden wall is not drawn");
}
