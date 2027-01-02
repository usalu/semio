//! 🖼️ Trinity Rewriting viewer — one drawn side of the rule, read-only, with the same role marks as the editor.

use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::viewer::rewriting::messages::Message;
use crate::viewer::rewriting::rule_views::{rule_view, RuleSide};
use semio_plugin::plugin_app_close_prelude::{button, column, row, text, Buildable, Component, HasBase, HasStackLayout, Liveness, SurfaceKind as SemanticSurfaceKind, Trigger};
use semio_plugin::{BuiltNode, HasChildren, Locale, UiAssemblyResult};

#[path = "board.rs"]
mod board;
pub use board::{board_physical_handle_ids, board_handle_id, board_handle_parts, board_scene, board_scene_from_snapshot, board_record_page_with_snapshot, board_record_page_with_selection, PreparedBoardSnapshot, BoardPageSelection, board_wildcard_handle_id, board_record_page, editable_board_record_page, uncropped_board_scene, uncropped_editable_board_scene, BoardRecordPage};

pub const WINDOW_LEFT: &str = "trinity-rewriting-view-left";
pub const WINDOW_RIGHT: &str = "trinity-rewriting-view-right";
pub const BODY_LEFT: &str = "trinity.rewriting.view.left";
pub const BODY_RIGHT: &str = "trinity.rewriting.view.right";

/// 🗣️ Reports only the portions a board could display.
pub fn board_visibility_notice(locale: Locale, nodes: usize, total_nodes: usize, edges: usize, total_edges: usize) -> Option<String> {
    match (nodes < total_nodes, edges < total_edges) {
        (true, true) => Some(Message::ShownPartBoth.fill(locale, &[&nodes.to_string(), &total_nodes.to_string(), &edges.to_string(), &total_edges.to_string()])),
        (true, false) => Some(Message::ShownPart.fill(locale, &[&nodes.to_string(), &total_nodes.to_string()])),
        (false, true) => Some(Message::ShownPartEdges.fill(locale, &[&edges.to_string(), &total_edges.to_string()])),
        (false, false) => None,
    }
}

/// 🚧️ Shows a localized status when the actual snapshot exceeds the shared wire budget.
pub fn board_payload_notice(id: &str, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let refusal = || semio_plugin::PluginAssemblyError::new("trinity.rewriting.board-status", "Board status did not fit its UI text budget");
    let label = semio_plugin::UiLabel::try_from_str(Message::BoardPayloadLimit.text(locale)).map_err(|_| refusal())?;
    text(label).try_id(id).map_err(|_| refusal())?.try_build().map_err(|_| refusal())
}

/// 🚚️ Publishes pages only to an addressed receiver, or a bounded inline scene.
pub fn publish_board(id: &str, scene: semio_plugin::Board2dScene, name: &str, description: Option<&str>, view: &semio_plugin::ViewModel, body_key: &str) -> UiAssemblyResult<BuiltNode> {
    let result = if let Some(requests) = semio_plugin::WindowResourceRequests::scene(view, body_key) {
        semio_plugin::scene_surface_with_resources(id, SemanticSurfaceKind::Board2d, scene, name, description, &requests).map(Some)
    } else {
        semio_plugin::scene_surface_within_credits(id, SemanticSurfaceKind::Board2d, &scene, name, description)
    };
    match result { Ok(Some(surface)) => Ok(surface), _ => board_payload_notice(id, view.locale) }
}

/// 🗣️ Places a visible count beside an admitted board while keeping its accessible description.
fn present_viewer_board(id: &str, surface: BuiltNode, notice: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let Some(notice) = notice.filter(|_| matches!(&surface.component, Component::Surface(_))) else { return Ok(surface); };
    let refusal = || semio_plugin::PluginAssemblyError::new("trinity.rewriting.board-status", "Board status did not fit its UI text budget");
    let label = semio_plugin::UiLabel::try_from_str(notice).map_err(|_| refusal())?;
    let status = text(label).try_id(&format!("{id}.notice")).map_err(|_| refusal())?.try_build().map_err(|_| refusal())?;
    column().grow(true).try_id(&format!("{id}.content")).map_err(|_| refusal())?
        .try_child(status).map_err(|_| refusal())?.try_child(surface).map_err(|_| refusal())?
        .try_build().map_err(|_| refusal())
}

/// 📑️ Reads only the exact mounted window and body page request; ambiguous requests fail closed.
pub fn requested_viewer_page(view: &semio_plugin::ViewModel, body: &str) -> usize {
    let Some(window) = view.window_id.as_deref() else { return 0; };
    let mut matching = view.tree_windows.iter().filter(|request| request.body_key == body && request.node_key == window && request.open.is_none() && request.rows == 1);
    let Some(request) = matching.next() else { return 0; };
    if matching.next().is_some() { return 0; }
    request.offset as usize
}

/// 🪪️ Reads the exact request generation carried by the owning window's reserved companion row.
pub fn requested_viewer_page_generation(view: &semio_plugin::ViewModel, body: &str) -> Option<u32> {
    view.window_id.as_ref()?;
    let mut matching = view.tree_windows.iter().filter(|request| request.body_key == body && request.node_key == "framework.board-page-generation.v1" && request.open.is_none() && request.rows == 1 && request.offset > 0);
    let first = matching.next()?;
    if matching.next().is_some() { return None; }
    Some(first.offset)
}

/// 📷️ Frames a bounded page at its authored positions.
pub fn viewer_page_camera_coordinates(view: &RuleView) -> (f64, f64, f64) {
    use semio_framework_canvas::camera::{fit_camera, ContentBounds, Viewport, CONTENT_FIT_PADDING_PX};
    let radius = |dimension: f64| if dimension.is_finite() { dimension.max(0.0) * 0.5 } else { 0.0 };
    let mut bounds = ContentBounds { min_x: f64::INFINITY, min_y: f64::INFINITY, max_x: f64::NEG_INFINITY, max_y: f64::NEG_INFINITY };
    for node in view.nodes.iter().filter(|node| node.x.is_finite() && node.y.is_finite()) {
        let (half_w, half_h) = (radius(node.width), radius(node.height));
        bounds.min_x = bounds.min_x.min((node.x - half_w).max(-f64::MAX));
        bounds.max_x = bounds.max_x.max((node.x + half_w).min(f64::MAX));
        bounds.min_y = bounds.min_y.min((node.y - half_h).max(-f64::MAX));
        bounds.max_y = bounds.max_y.max((node.y + half_h).min(f64::MAX));
    }
    if !bounds.min_x.is_finite() { return (0.0, 0.0, 1.0); }
    let viewport = Viewport { width: 408, height: 248, dpr: 1.0 };
    let fitted = fit_camera(&bounds, &viewport, CONTENT_FIT_PADDING_PX);
    (bounds.min_x * 0.5 + bounds.max_x * 0.5, bounds.min_y * 0.5 + bounds.max_y * 0.5, fitted.zoom.min(1.0))
}

/// 🖼️ Encodes the bounded page camera for a scene.
pub fn viewer_page_camera(view: &RuleView) -> String {
    let (x, y, zoom) = viewer_page_camera_coordinates(view);
    semio_framework_pack_json::json!({"x": x, "y": y, "zoom": zoom}).to_string()
}

/// 🔘️ Builds one exact-window framework page request.
fn viewer_page_button(id: &str, label: &str, window: &str, page: Option<u32>) -> UiAssemblyResult<BuiltNode> {
    let refusal = || semio_plugin::PluginAssemblyError::new("trinity.rewriting.board-page", "Board page controls did not fit their UI budget");
    let label = semio_plugin::UiLabel::try_from_str(label).map_err(|_| refusal())?;
    let mut builder = button(label).try_id(id).map_err(|_| refusal())?;
    if let Some(page) = page {
        let mut args = semio_plugin::UiMapBuilder::try_new().ok_or_else(refusal)?;
        let window = semio_plugin::UiText::try_from_str(window).ok_or_else(refusal)?;
        args.push("windowId".to_owned(), semio_plugin::UiValue::Text(window)).map_err(|_| refusal())?;
        args.push("page".to_owned(), semio_plugin::UiValue::Number(page as f64)).map_err(|_| refusal())?;
        let action = semio_plugin::ActionId::try_v1("framework", "setFormPage").ok_or_else(refusal)?;
        builder = builder.try_on_with(Trigger::Activate, action, semio_plugin::UiValue::Map(args.finish())).map_err(|_| refusal())?;
    }
    let mut node = builder.try_build().map_err(|_| refusal())?;
    node.disabled = page.is_none();
    Ok(node)
}

/// 🗂️ Adds bounded page controls without replacing an admitted Board or a refusal.
pub fn present_viewer_page(id: &str, surface: BuiltNode, notice: Option<&str>, page: &BoardRecordPage, view: &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let admitted = matches!(&surface.component, Component::Surface(_));
    let body = present_viewer_board(id, surface, notice)?;
    if !admitted || (page.pages <= 1 && page.unavailable_nodes == 0 && page.unavailable_edges == 0) { return Ok(body); }
    let refusal = || semio_plugin::PluginAssemblyError::new("trinity.rewriting.board-page", "Board page controls did not fit their UI budget");
    let label = |value: &str| semio_plugin::UiLabel::try_from_str(value).map_err(|_| refusal());
    let line = |key: &str, value: &str| text(label(value)?).try_id(key).map_err(|_| refusal())?.try_build().map_err(|_| refusal());
    let mut layout = column().grow(true).try_id(&format!("{id}.paged")).map_err(|_| refusal())?;
    if page.pages > 1 {
        let value = Message::GraphPage.fill(view.locale, &[&(page.index + 1).to_string(), &page.pages.to_string()]);
        let mut controls = row().wrap(true).try_id(&format!("{id}.pages")).map_err(|_| refusal())?;
        let mut page_label = line(&format!("{id}.page"), &value)?;
        page_label.accessibility.live = Liveness::Polite;
        let window = view.window_id.as_deref().filter(|id| semio_plugin::UiText::try_from_str(id).is_some());
        if let Some(window) = window {
            let previous = page.index.checked_sub(1).and_then(|index| u32::try_from(index).ok());
            let next = page.index.checked_add(1).filter(|index| *index < page.pages).and_then(|index| u32::try_from(index).ok());
            controls = controls.try_child(viewer_page_button(&format!("{id}.previous"), Message::PreviousGraphPage.text(view.locale), window, previous)?).map_err(|_| refusal())?;
            controls = controls.try_child(page_label).map_err(|_| refusal())?;
            controls = controls.try_child(viewer_page_button(&format!("{id}.next"), Message::NextGraphPage.text(view.locale), window, next)?).map_err(|_| refusal())?;
        } else {
            controls = controls.try_child(line(&format!("{id}.page"), &value)?).map_err(|_| refusal())?;
            controls = controls.try_child(line(&format!("{id}.page-unavailable"), Message::GraphPageUnavailable.text(view.locale))?).map_err(|_| refusal())?;
        }
        layout = layout.try_child(controls.try_build().map_err(|_| refusal())?).map_err(|_| refusal())?;
        if page.pages as u128 > u32::MAX as u128 + 1 {
            layout = layout.try_child(line(&format!("{id}.page-limit"), Message::GraphPageLimit.text(view.locale))?).map_err(|_| refusal())?;
        }
    }
    if page.unavailable_nodes != 0 || page.unavailable_edges != 0 {
        let value = Message::GraphRecordsUnavailable.fill(view.locale, &[&page.unavailable_nodes.to_string(), &page.unavailable_edges.to_string()]);
        layout = layout.try_child(line(&format!("{id}.unavailable"), &value)?).map_err(|_| refusal())?;
    }
    layout.try_child(body).map_err(|_| refusal())?.try_build().map_err(|_| refusal())
}

/// 👁️ The scene of one side.
pub fn render(state: &RewritingSnapshot, side: RuleSide, view_state: &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let locale = view_state.locale;
    let view = rule_view(&state.rule, &state.rule_layout, side, locale);
    let (total_nodes, total_edges) = (view.nodes.len(), view.edges.len());
    let (surface, name) = match side {
        RuleSide::Left => (BODY_LEFT, semio_plugin::surface_name(locale, "Rule left side", "Regel linke Seite")),
        RuleSide::Right => (BODY_RIGHT, semio_plugin::surface_name(locale, "Rule right side", "Regel rechte Seite")),
    };
    let requested = requested_viewer_page(view_state, surface);
    if requested == 0 {
        if let Some(mut scene) = board::uncropped_board_scene(&view, r#"{"x":0,"y":0,"zoom":1}"#.into()) {
            scene.browse = true;
            return publish_board(surface, scene, name, None, view_state, surface);
        }
    }
    let (mut page, snapshot) = board::board_record_page_with_snapshot(view, requested, false);
    let notice = board_visibility_notice(locale, page.view.nodes.len(), total_nodes, page.view.edges.len(), total_edges);
    let camera = if page.pages > 1 { viewer_page_camera(&page.view) } else { r#"{"x":0,"y":0,"zoom":1}"#.into() };
    drop(std::mem::take(&mut page.view));
    let Some(snapshot) = snapshot else {
        return board_payload_notice(surface, locale);
    };
    let mut scene = board::board_scene_from_snapshot(snapshot, camera);
    scene.browse = true;
    if requested > page.index { if let Some(generation) = requested_viewer_page_generation(view_state, surface) { scene.page_resolution = Some(semio_ui_scene::BoardPageResolution { requested: requested as u32, resolved: page.index as u32, generation }); } }
    let board = publish_board(surface, scene, name, notice.as_deref(), view_state, surface)?;
    present_viewer_page(surface, board, notice.as_deref(), &page, view_state)
}

#[cfg(test)]
mod transport_tests {
    use super::*;
    use semio_plugin::plugin_app_close_prelude::{Component, window_resource};

    #[test]
    fn viewer_page_request_binds_exact_window_and_body() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("page-requests.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let mut view = semio_plugin::ViewModel::new(Locale::En, semio_plugin::Terminology::Native);
            view.window_id = row["window"].as_str().map(str::to_owned);
            for request in row["requests"].as_array().unwrap() {
                view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: request["body"].as_str().unwrap().into(), node_key: request["node"].as_str().unwrap().into(), open: request["open"].as_bool(), offset: request["offset"].as_u64().unwrap() as u32, rows: request["rows"].as_u64().unwrap() as u32 });
            }
            assert_eq!(requested_viewer_page(&view, row["body"].as_str().unwrap()), row["page"].as_u64().unwrap() as usize);
        }
    }

    #[test]
    fn viewer_page_controls_target_the_exact_window_and_keep_the_board() {
        let mut view = semio_plugin::ViewModel::new(Locale::En, semio_plugin::Terminology::Native);
        view.window_id = Some("left-1".into());
        for (index, previous, next) in [(0,None,Some(1)),(1,Some(0),Some(2)),(2,Some(1),None)] {
            let page = board::BoardRecordPage { view: RuleView::default(), index, pages: 3, unavailable_nodes: 0, unavailable_edges: 0 };
            let scene = semio_plugin::Board2dScene::base(r#"{"nodes":[],"edges":[]}"#.into(), "{}".into(), false);
            let board = publish_board("board", scene, "Board", None, &view, "body").unwrap();
            let result = present_viewer_page("board", board, None, &page, &view).unwrap();
            let children: Vec<_> = result.children.iter().collect();
            assert_eq!(children.len(), 2);
            assert!(matches!(&children[1].component, Component::Surface(_)));
            let controls: Vec<_> = children[0].children.iter().collect();
            assert_eq!(controls.len(), 3);
            for (button, expected) in [(controls[0], previous), (controls[2], next)] {
                assert_eq!(button.disabled, expected.is_none());
                if let Some(expected) = expected {
                    let binding = button.bindings.iter().next().expect("framework page action");
                    assert_eq!(binding.action.scope.as_str(), "framework");
                    assert_eq!(binding.action.name.as_str(), "setFormPage");
                    assert_eq!(binding.action.version, 1);
                    let args = serde_json::to_value(binding.args.as_ref().unwrap()).unwrap();
                    assert_eq!(args["windowId"], "left-1");
                    assert_eq!(args["page"], expected);
                } else { assert!(button.bindings.is_empty()); }
            }
        }
    }

    #[test]
    fn render_second_page_preserves_the_multigraph_for_each_exact_window() {
        use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
        use crate::standards::v1::subsets::any::schema::rule::{RuleEdge, RuleEndpoint, RuleNode, RulePort, RuleRole};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("render-page.json")).unwrap();
        let count = fixture["edgeCount"].as_u64().unwrap() as usize;
        let first = fixture["firstPageEdges"].as_u64().unwrap() as usize;
        let mut state = RewritingSnapshot::default();
        for row in fixture["nodes"].as_array().unwrap() {
            let id = row["id"].as_str().unwrap();
            state.rule.nodes.push(RuleNode { var: id.into(), role: RuleRole::Preserve, ports: if id == "a" { vec![RulePort { id: fixture["loopPort"].as_str().unwrap().into(), ..Default::default() }] } else { Vec::new() }, ..Default::default() });
            state.rule_layout.insert(id.into(), LayoutPoint { x: row["x"].as_f64().unwrap(), y: row["y"].as_f64().unwrap() });
        }
        for index in 0..count {
            let (source, target) = if index % 2 == 0 { ("a", "b") } else { ("b", "a") };
            state.rule.edges.push(RuleEdge { var: format!("e{index}"), role: RuleRole::Preserve, directed: true, source: RuleEndpoint { node: source.into(), port: None }, target: RuleEndpoint { node: target.into(), port: None }, ..Default::default() });
        }
        let port = fixture["loopPort"].as_str().unwrap();
        state.rule.edges.push(RuleEdge { var: "loop".into(), role: RuleRole::Preserve, directed: true, source: RuleEndpoint { node: "a".into(), port: Some(port.into()) }, target: RuleEndpoint { node: "a".into(), port: Some(port.into()) }, ..Default::default() });
        for (id, role) in [("left-only", RuleRole::Delete), ("right-only", RuleRole::Create)] {
            state.rule.edges.push(RuleEdge { var: id.into(), role, directed: true, source: RuleEndpoint { node: "a".into(), port: None }, target: RuleEndpoint { node: "b".into(), port: None }, ..Default::default() });
        }
        for (side, body, window) in [(RuleSide::Left, BODY_LEFT, fixture["windows"][0].as_str().unwrap()), (RuleSide::Right, BODY_RIGHT, fixture["windows"][1].as_str().unwrap())] {
            let mut view = semio_plugin::ViewModel::new(Locale::En, semio_plugin::Terminology::Native);
            view.window_id = Some(window.into());
            view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: body.into(), node_key: window.into(), open: None, offset: 1, rows: 1 });
            view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: body.into(), node_key: "foreign-window".into(), open: None, offset: 0, rows: 1 });
            let result = render(&state, side, &view).unwrap();
            let mut pending = vec![&result];
            let mut surface = None;
            let mut previous = None;
            while let Some(node) = pending.pop() {
                if matches!(&node.component, Component::Surface(_)) { surface = Some(node); }
                if node.key.as_str() == format!("{body}.previous") { previous = Some(node); }
                pending.extend(node.children.iter());
            }
            let previous = previous.expect("second page control");
            let args = serde_json::to_value(previous.bindings.iter().next().unwrap().args.as_ref().unwrap()).unwrap();
            assert_eq!(args["windowId"], window);
            assert_eq!(args["page"], 0);
            let surface = surface.expect("admitted board surface");
            let lane = surface.children.iter().find(|child| child.key.as_str() == semio_ui_scene::Board2dSceneLane::Snapshot.body_key()).unwrap();
            let mut payload = String::new();
            let mut pending = vec![lane];
            while let Some(node) = pending.pop() {
                if let Component::Text(text) = &node.component { payload.push_str(&text.packed_payload()); }
                pending.extend(node.children.iter().rev());
            }
            let snapshot: serde_json::Value = serde_json::from_str(&payload).unwrap();
            let nodes = snapshot["nodes"].as_array().unwrap();
            for expected in fixture["nodes"].as_array().unwrap() {
                let node = nodes.iter().find(|node| node["id"] == expected["id"]).unwrap();
                assert_eq!((node["x"].as_f64().unwrap(), node["y"].as_f64().unwrap()), (expected["x"].as_f64().unwrap(), expected["y"].as_f64().unwrap()));
            }
            let handles: std::collections::HashSet<&str> = nodes.iter().flat_map(|node| node["handles"].as_array().unwrap().iter().map(|handle| handle["id"].as_str().unwrap())).collect();
            let edges = snapshot["edges"].as_array().unwrap();
            assert_eq!(edges.len(), count - first + 2);
            for (index, edge) in edges.iter().enumerate() {
                if index < count - first { assert_eq!(edge["id"], format!("e{}", first + index)); }
                assert!(handles.contains(edge["source"].as_str().unwrap()));
                assert!(handles.contains(edge["target"].as_str().unwrap()));
            }
            let loop_edge = &edges[count - first];
            assert_eq!(loop_edge["id"], "loop");
            assert_eq!(loop_edge["source"], board::board_handle_id("a", port));
            assert_eq!(loop_edge["target"], format!("s1:a{port}"));
            assert_ne!(loop_edge["source"], loop_edge["target"]);
            let marked = &edges[count - first + 1];
            let (id, tone) = match side { RuleSide::Left => ("left-only", "removed-directed"), RuleSide::Right => ("right-only", "added-directed") };
            assert_eq!(marked["id"], id);
            assert_eq!(marked["edgeKind"], tone);
        }
    }

    #[test]
    fn bounded_graph_pages_use_the_shared_camera_range_and_node_extents() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("page-camera.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let nodes = row["nodes"].as_array().unwrap().iter().map(|node| {
                let [x, y, width, height]: [f64; 4] = std::array::from_fn(|i| node[i].as_f64().unwrap());
                semio_plugin::NodeGraphNodeRecord { x, y, width, height, ..Default::default() }
            }).collect();
            let (x, y, zoom) = viewer_page_camera_coordinates(&RuleView { nodes, ..Default::default() });
            let expected: [f64; 3] = std::array::from_fn(|i| row["camera"][i].as_f64().unwrap());
            for (actual, expected) in [x, y, zoom].into_iter().zip(expected) {
                assert!((actual - expected).abs() < 1e-10, "{}: {actual} != {expected}", row["name"]);
            }
        }
    }

    #[test]
    fn multi_page_viewer_frames_the_current_page() {
        let view = RuleView { nodes: vec![
            semio_plugin::NodeGraphNodeRecord { id: "a".into(), x: 10_000.0, y: 200.0, ..Default::default() },
            semio_plugin::NodeGraphNodeRecord { id: "b".into(), x: 10_200.0, y: 400.0, ..Default::default() },
        ], ..Default::default() };
        let camera: serde_json::Value = serde_json::from_str(&viewer_page_camera(&view)).unwrap();
        assert_eq!(camera["x"], 10_100.0);
        assert_eq!(camera["y"], 300.0);
        assert!(camera["zoom"].as_f64().unwrap() > 0.0);
    }

    #[test]
    fn viewer_displays_only_clipped_counts_without_hiding_the_board() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("visibility.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let count = |key: &str| row[key].as_u64().unwrap() as usize;
            for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
                let expected = row[key].as_str();
                let notice = board_visibility_notice(locale, count("nodes"), count("totalNodes"), count("edges"), count("totalEdges"));
                assert_eq!(notice.as_deref(), expected);
                let view = semio_plugin::ViewModel::new(locale, semio_plugin::Terminology::Native);
                let scene = semio_plugin::Board2dScene::base(r#"{"nodes":[],"edges":[]}"#.into(), "{}".into(), false);
                let board = publish_board("board", scene, "Board", notice.as_deref(), &view, "body").unwrap();
                let result = present_viewer_board("board", board, notice.as_deref()).unwrap();
                if let Some(expected) = expected {
                    let children: Vec<_> = result.children.iter().collect();
                    assert_eq!(children.len(), 2);
                    let Component::Text(status) = &children[0].component else { panic!("visible notice required") };
                    assert_eq!(status.value.0.as_str(), expected);
                    assert!(matches!(&children[1].component, Component::Surface(_)));
                    assert_eq!(children[1].accessibility.description.as_ref().map(|label| label.0.as_str()), Some(expected));
                } else {
                    assert!(matches!(&result.component, Component::Surface(_)));
                    assert!(result.accessibility.description.is_none());
                }
            }
        }
    }

    #[test]
    fn viewer_does_not_claim_a_board_when_transport_refuses() {
        let refusal = board_payload_notice("board", Locale::En).unwrap();
        let result = present_viewer_board("board", refusal, Some("2 of 3 nodes are shown.")).unwrap();
        assert!(matches!(&result.component, Component::Text(_)));
        assert!(result.children.is_empty());
    }

    #[test]
    fn large_board_uses_addressed_pages_or_localized_refusal() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("transport.json")).unwrap();
        let count = fixture["paddingBytes"].as_u64().unwrap() as usize;
        let source = format!(r#"{{"nodes":[],"edges":[],"padding":"{}"}}"#, "x".repeat(count));
        let parsed: serde_json::Value = serde_json::from_str(&source).unwrap();
        assert_eq!(parsed["padding"].as_str().unwrap().len(), count);
        let scene = semio_plugin::Board2dScene::base(source, "{}".into(), false);
        let mut view = semio_plugin::ViewModel::new(Locale::De, semio_plugin::Terminology::Native);
        view.window_id = Some(fixture["windowId"].as_str().unwrap().into());
        let refusal = publish_board("board", scene.clone(), "Board", None, &view, "body").unwrap();
        assert!(matches!(refusal.component, Component::Text(_)));
        view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: fixture["otherBodyKey"].as_str().unwrap().into(), node_key: window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: 0, rows: 0 });
        assert!(matches!(publish_board("board", scene.clone(), "Board", None, &view, "body").unwrap().component, Component::Text(_)));
        view.tree_windows[0].body_key = fixture["bodyKey"].as_str().unwrap().into();
        let surface = publish_board("board", scene, "Board", None, &view, "body").unwrap();
        assert!(matches!(surface.component, Component::Surface(_)));
        let lane = surface.children.iter().find(|child| child.key.as_str() == semio_ui_scene::Board2dSceneLane::Snapshot.body_key()).unwrap();
        assert!(lane.children.iter().any(|child| window_resource::WindowResourcePage::parse(child.key.as_str()).is_some()));
    }
}
