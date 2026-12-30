extern crate semio_os_kernel as protocol;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use semio_s_artifact_lowpoly_lowpoly_panels::layers::*;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::{active_object, LowpolyView};
use semio_s_artifact_lowpoly_lowpoly_kit::{lowpoly_action, ui_label, ui_value_map, ui_value_number};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyPaintLayer;
use semio_plugin::tree_item_with_action;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::lowpoly_play_labels;
use crate::context::{app, render as render_body};
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolySnapshot, snapshot::LowpolyTransform};
use semio_plugin::{TreeWindowRequest, ViewModel, TREE_WINDOW_DEFAULT_ROWS};

#[semio_framework_async_macros::async_test]
async fn layers_panel_lists_the_base_layer() {
    let mut a = app().await;
    let json = render_body(&mut a, LOWPOLY_PLAY_BODY_LAYERS).await;
    assert!(json.contains("lowpoly-layer:0"));
}

//#region 🪟️WindowLaws
/// 🪟️ A paint stack an order of magnitude past one viewport, on an object with no mesh handle — the
/// layers panel reads `paint_layers` alone, so the stack is all this law needs.
fn oversized(layers: usize) -> (LowpolySnapshot, LowpolyConfig) {
    let mut snapshot = LowpolySnapshot::default();
    snapshot.objects.push(semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyObject { texture_size: None, mesh_state:None,
        id: "obj-0".into(),
        name: "Object 0".into(),
        transform: LowpolyTransform::default(),
        smooth_shading: false,
        mesh: None,
        paint_layers: (0..layers).map(|index| LowpolyPaintLayer { id: format!("layer-{index}"), name: format!("Layer {index}"), visible: true, opacity: 1.0, blend_mode: "normal".into(), pixels: Vec::new() }).collect(),
        mesh_content: String::new(),
    });
    (snapshot, LowpolyConfig { active_object_id: "obj-0".into(), ..Default::default() })
}

/// 🪟️ The panel body exactly as the host reads it, for the host-known windows in `requests`.
fn window_body(snapshot: &LowpolySnapshot, config: &LowpolyConfig, requests: Vec<TreeWindowRequest>) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view_state = ViewModel { tree_windows: requests, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let labels = lowpoly_play_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let node = render(LowpolyView { snapshot, config }, labels, &TreeWindows::for_body(&view_state, LOWPOLY_PLAY_BODY_LAYERS)).expect("lowpoly layers tree assembly");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("lowpoly layers tree projection")
}

fn request(open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: LOWPOLY_PLAY_BODY_LAYERS.into(), node_key: "lowpoly-play-layers.paint".into(), open, offset, rows }
}

#[test]
fn an_object_can_add_a_first_layer_and_an_empty_document_cannot() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/empty-stack.json")).expect("empty stack fixture");
    for row in rows.as_array().expect("cases") {
        let (mut snapshot, mut config) = oversized(row["layers"].as_u64().unwrap() as usize);
        if row["object"] == false { snapshot.objects.clear(); }
        config.active_paint_layer = row["active"].as_u64().unwrap() as u32;
        let body = window_body(&snapshot, &config, Vec::new());
        assert_eq!(body.matches("\"key\":\"lowpoly-layer-op:add\"").count(), row["addCount"].as_u64().unwrap() as usize, "{}", row["name"]);
    }
}

#[test]
fn only_the_active_layer_row_is_selected() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/layer-selection.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let (snapshot, mut config) = oversized(2);
        config.active_paint_layer = case["active"].as_u64().unwrap() as u32;
        let tree: serde_json::Value = serde_json::from_str(&window_body(&snapshot, &config, Vec::new())).unwrap();
        let mut nodes = vec![&tree];
        let mut selected = [false; 2];
        let mut found = [false; 2];
        while let Some(node) = nodes.pop() {
            for index in 0..2 {
                if node["key"] == format!("lowpoly-layer:{index}") {
                    found[index] = true;
                    selected[index] = node["component"]["selected"].as_bool().expect("each layer row declares its choice state");
                }
            }
            nodes.extend(node["children"].as_array().into_iter().flatten());
        }
        assert_eq!(found, [true, true]);
        assert_eq!(selected.to_vec(), case["selected"].as_array().unwrap().iter().map(|value| value.as_bool().unwrap()).collect::<Vec<_>>());
    }
}

/// 🪟️ Law (a): the paint section stamps its full extent and materialises at most one viewport — no
/// `+N`, and nothing truncated away.
#[test]
fn an_oversized_paint_stack_stamps_its_total_and_never_a_continuation_row() {
    let (snapshot, config) = oversized(300);
    let json = window_body(&snapshot, &config, Vec::new());
    assert!(json.contains("\"total\":300"), "the paint section stamps its full extent: {json}");
    assert!(!json.contains(".more"), "no continuation row survives: {json}");
    assert!(!json.contains("\"+"), "no `+N` label survives: {json}");
    assert!(json.matches("\"key\":\"lowpoly-layer:").count() <= TREE_WINDOW_DEFAULT_ROWS as usize, "first paint materialises about one viewport: {json}");
}

/// 🪟️ Law (b): a section the host closed stamps its total and materialises nothing.
#[test]
fn a_closed_paint_section_stamps_its_total_and_materialises_no_children() {
    let (snapshot, config) = oversized(300);
    let json = window_body(&snapshot, &config, vec![request(Some(false), 0, 0)]);
    assert!(json.contains("\"total\":300"), "a closed section still stamps its extent: {json}");
    assert!(!json.contains("\"key\":\"lowpoly-layer:"), "a closed section materialises no rows: {json}");
}

/// 🪟️ Law (c): a host window materialises exactly `[offset, offset + rows)`, keyed by the layer's own
/// stack index — never renumbered per window.
#[test]
fn a_host_window_materialises_exactly_its_slice() {
    let (snapshot, config) = oversized(300);
    let json = window_body(&snapshot, &config, vec![request(Some(true), 120, 10)]);
    assert!(json.contains("\"offset\":120"), "the section reports its offset: {json}");
    for index in 120..130 {
        assert!(json.contains(&format!("\"key\":\"lowpoly-layer:{index}\"")), "row {index} is inside the window: {json}");
    }
    assert!(!json.contains("\"key\":\"lowpoly-layer:119\""), "the row before the window stays out: {json}");
    assert!(!json.contains("\"key\":\"lowpoly-layer:130\""), "the row after the window stays out: {json}");
}

/// 🪟️ Law (d) for an UNBOUND tree: a paint layer is not a mesh pick target, so this tree declares no
/// interaction domain, stamps no granularity, and every row selects its layer through its row target's `setActivePaintLayer` activation.
#[test]
fn the_layer_tree_declares_no_domain_and_selects_per_row_target() {
    let (snapshot, config) = oversized(4);
    let json = window_body(&snapshot, &config, Vec::new());
    assert!(!json.contains("interactionDomain"), "the layer stack binds no domain: {json}");
    assert!(!json.contains("granularity"), "an unbound tree stamps no pick granularity: {json}");
    assert!(json.contains("setActivePaintLayer") && json.contains("layerIndex"), "every layer row carries its own target: {json}");
    assert!(!json.contains("\"onActivate\"") && !json.contains("\"onClick\""), "no row binds a button-like activation of its own: {json}");
}
//#endregion 🪟️WindowLaws

/// 🖼️ Every row shows a picture of its own pixels, is draggable, drops and renames through `paintLayer`, and the move rows exist
/// only where a move is possible.
#[test]
fn layer_rows_carry_thumbnails_drag_rename_and_bounded_moves() {
    let (mut snapshot, config) = oversized(2);
    snapshot.objects[0].texture_size = Some(16);
    snapshot.objects[0].paint_layers[1].pixels = [255, 0, 0, 255].repeat(256);
    let body = window_body(&snapshot, &config, Vec::new());
    assert!(body.contains("data:image/png;base64,"), "the painted layer has a thumbnail");
    assert!(body.contains("application/x-semio-tree-row-reorder"), "rows are draggable");
    assert!(body.contains("rename"), "rows rename inline");
    assert!(body.contains("100 % · Normal"), "the blend mode is named, not its id");
    assert!(body.contains("lowpoly-layer-op:up"));
    assert!(!body.contains("lowpoly-layer-op:down"), "the bottom layer cannot move down");
}

/// 🎨️ The colour section offers the picker, the default swatches and every further colour the textures show.
#[test]
fn the_colour_section_offers_the_picker_the_palette_and_the_document_colours() {
    let (mut snapshot, config) = oversized(1);
    snapshot.objects[0].texture_size = Some(16);
    let bare = window_body(&snapshot, &config, Vec::new());
    assert!(bare.contains("lowpoly-paint-color") && bare.contains("lowpoly-palette.9"));
    let tree: serde_json::Value = serde_json::from_str(&bare).expect("projected colour panel");
    let mut nodes = vec![&tree];
    let hex = loop {
        let node = nodes.pop().expect("hex input is present");
        if node["key"] == "hex" {
            break node;
        }
        nodes.extend(node["children"].as_array().into_iter().flatten());
    };
    assert!(hex["bindings"].as_array().into_iter().flatten().any(|binding| {
        binding["trigger"] == "commit" && binding["action"]["name"] == "paintColor"
    }), "the hex input applies a committed value: {hex}");
    assert!(!bare.contains("lowpoly-used"), "an unpainted document adds no colour");
    snapshot.objects[0].paint_layers[0].pixels = [18, 52, 86, 255].repeat(256);
    assert!(window_body(&snapshot, &config, Vec::new()).contains("#123456"));
}

/// 🎨️ Only textures with contributing paint need a composite for the palette.
#[test]
fn the_palette_does_not_composite_empty_hidden_or_fully_transparent_stacks() {
    use semio_s_artifact_lowpoly_lowpoly_engine::{clear_render_cache, render_cache_stats};

    let (mut snapshot, config) = oversized(1);
    let mut hidden = snapshot.objects[0].clone();
    hidden.id = "hidden".into();
    hidden.texture_size = Some(16);
    hidden.paint_layers[0].pixels = [18, 52, 86, 255].repeat(256);
    hidden.paint_layers[0].visible = false;
    let mut transparent = hidden.clone();
    transparent.id = "transparent".into();
    transparent.paint_layers[0].visible = true;
    transparent.paint_layers[0].opacity = 0.0;
    let mut painted = hidden.clone();
    painted.id = "painted".into();
    painted.paint_layers[0].visible = true;
    snapshot.objects.extend([hidden, transparent, painted]);

    clear_render_cache();
    let body = window_body(&snapshot, &config, Vec::new());
    assert!(body.contains("#123456"));
    assert_eq!(render_cache_stats().texture_composites, 1);
}

/// 🔲️ The texture section offers every size and the PNG exchange.
#[test]
fn the_texture_section_offers_sizes_and_png_exchange() {
    let (snapshot, config) = oversized(1);
    let body = window_body(&snapshot, &config, Vec::new());
    for part in ["lowpoly-texture-size", "resizePaintTexture", "1024 × 1024", "exportPaintTexture", "loadPaintTextureRequest"] {
        assert!(body.contains(part), "{part}");
    }
}
