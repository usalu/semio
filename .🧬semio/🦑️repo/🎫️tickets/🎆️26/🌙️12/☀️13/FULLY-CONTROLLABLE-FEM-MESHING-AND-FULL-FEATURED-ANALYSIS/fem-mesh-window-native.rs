use semio_plugin::{ActionId, BuiltNode, TreeWindowRequest, TreeWindows, ViewModel};
use semio_s_fem_app_surface::{fem_mesh_labels, mesh_size_create_on_entity, mesh_size_inspection_rows, render_mesh_panel, AdaptiveHistoryView, AdaptivePassView, MeshPanelContext, MeshPanelModel, MeshSettingsView, MeshSizeView, MeshTargetChoices, MeshTargetKind, MeshReportView, SingularityKindView, SingularityView};
use semio_ui_contract::{Component, TREE_WINDOW_PATH_SEPARATOR, UI_DOCUMENT_NODES};
use semio_ui_locale::{Locale, Terminology};

fn find<'a>(node: &'a BuiltNode, key: &str) -> Option<&'a BuiltNode> {
    if node.key.as_str() == key {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, key))
}

fn nodes(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(nodes).sum::<usize>()
}

fn model(dimension: usize, count: usize, point: &[f64]) -> MeshPanelModel {
    let owner = if dimension == 2 { MeshTargetKind::Region } else { MeshTargetKind::Solid };
    let point = point.iter().copied().chain(std::iter::once(0.5)).take(dimension).collect::<Vec<_>>();
    MeshPanelModel {
        settings: MeshSettingsView {
            order: "linear".into(), size: Some(0.5), min_size: 0.1, max_size: 3.0, growth_rate: 1.3,
            min_angle: 19.0, max_elements: 50_000, smoothing_iterations: 0, singularity_mode: "none".into(),
            corner_angle: 200.0, size_ratio: 0.5, singularity_radius: None, point_loads: true,
            point_supports: true, adaptive_enabled: false, target_error: 12.0, adaptive_iterations: 2,
            singular_reach: 0.5, pass_growth: 1.2,
        },
        orders: vec!["linear", "quadratic"],
        violation: None,
        sizes: (0..count).map(|index| MeshSizeView {
            id: format!("override-{index:02}"), kind: MeshTargetKind::Point, target_id: String::new(),
            at: point.clone(), size: 0.2, radius: Some(1.0),
        }).collect(),
        targets: [MeshTargetKind::Node, MeshTargetKind::Element, owner, MeshTargetKind::Point].into_iter().map(|kind| MeshTargetChoices {
            kind, options: if kind == MeshTargetKind::Point { Vec::new() } else { vec![(kind.key().to_owned(), kind.key().to_owned())] },
        }).collect(),
        default_size: 0.5,
        point_dimension: dimension,
        reports: (0..count).map(|index| MeshReportView {
            owner_id: format!("report-{index:02}"),
            elements: 40 + index,
            nodes: 30,
            min_angle_deg: 23.0,
            max_angle_deg: 78.0,
            max_aspect_ratio: 2.0,
            min_edge: 0.1,
            max_edge: 1.0,
            angle_histogram: vec![0, 12, 16],
            bucket_deg: 10.0,
            singularities: (0..24).map(|i| SingularityView {
                at: [i as f64, 1.0], kind: SingularityKindView::PointSupport, size: 0.1,
            }).collect(),
            truncated: true,
            error_estimate: Some(5.0),
        }).collect(),
        adaptive: None,
    }
}

fn section_extent(node: &BuiltNode) -> (u32, u32) {
    let Component::TreeSection(props) = &node.component else { panic!("expected windowed TreeSection") };
    let window = props.window.as_ref().expect("logical extent");
    (window.total, window.offset)
}

#[test]
fn first_and_late_windows_preserve_all_admitted_controls() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../✏️s/🔌️plugins/🏗️fem/🧪️tests/🎚️config/mesh-override-window.json")).unwrap();
    let window = &fixture["window"];
    let count = window["count"].as_u64().unwrap() as usize;
    let offset = window["offset"].as_u64().unwrap() as u32;
    let rows = window["rows"].as_u64().unwrap() as u32;
    let last = window["lastId"].as_str().unwrap();
    let point = fixture["point"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    let mint = |name: &str, values| Ok((ActionId::try_v1("fem-window-test", name).unwrap(), Some(values)));
    for dimension in [2, 3] {
        let prefix = format!("fem{dimension}d-play-mesh");
        let body = format!("fem{dimension}d.play.mesh-panel");
        let section = format!("{prefix}.sizes.index");
        let key = format!("{prefix}.size.{last}");
        let context = MeshPanelContext { prefix: &prefix, labels: fem_mesh_labels(Locale::En), mint: &mint, window_id: None };
        let mut model = model(dimension, count, &point);
        let contextual_create = mesh_size_create_on_entity(&context, MeshTargetKind::Node, "node-17", 0.125).unwrap();
        let Component::TreeItem(create) = &contextual_create.component else { panic!("expected an Inspector create action") };
        let create = create.target.as_ref().unwrap();
        assert_eq!(create.activation.as_ref().map(|name| name.as_str()), Some("addMeshSize"));
        let args = create.args.as_ref().unwrap();
        assert!(args.iter().any(|(key, value)| key.as_str() == "targetId" && matches!(value, semio_ui_contract::UiValue::Text(value) if value.as_str() == "node-17")));
        assert!(args.iter().any(|(key, value)| key.as_str() == "size" && value == semio_ui_contract::UiValue::Number(0.125)));
        semio_plugin::retire_unplaced(contextual_create);
        let controls = mesh_size_inspection_rows(&context, model.sizes.last().unwrap(), &model.targets, dimension).unwrap();
        let inspection = semio_plugin::PanelTreeBuilder::new("mesh-window-test-inspector").unwrap()
            .section("mesh-window-test-selection", None, true, controls).unwrap().build().unwrap();
        let inspection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(inspection)).unwrap();
        assert!(inspection.contains(&format!("{key}.x.control")));
        assert!(inspection.contains(&format!("{key}.remove")));
        let passes = (0..count).map(|iteration| AdaptivePassView { iteration, elements: 100 + iteration, error_percent: 15.0 / (1 + iteration) as f64 }).collect();
        model.adaptive = Some(AdaptiveHistoryView { passes, target_percent: 2.0, iteration_limit: count, stop: None });
        let history_key = format!("{prefix}.adaptive-history.index");
        let report_index = format!("{prefix}.report.index");
        let last_report = format!("{prefix}.report.report-{:02}", count - 1);
        let report_branch = format!("{report_index}{TREE_WINDOW_PATH_SEPARATOR}{last_report}");
        let request = |node_key, offset, rows| TreeWindowRequest { body_key: body.clone(), node_key, open: Some(true), offset, rows };
        let first_view = ViewModel {
            tree_windows: vec![request(section.clone(), 0, rows), request(history_key.clone(), 0, rows), request(report_index.clone(), 0, rows)],
            ..ViewModel::new(Locale::En, Terminology::Native)
        };
        let first = render_mesh_panel(&context, &model, &TreeWindows::for_body(&first_view, &body)).expect("first viewport");
        let index = find(&first, &section).unwrap();
        let initial = (section_extent(index), index.children.len(), find(&first, &key).is_none(), nodes(&first));
        semio_plugin::retire_unplaced(first);
        assert_eq!(initial.0, (count as u32, 0));
        assert_eq!(initial.1, rows as usize);
        assert!(initial.2 && initial.3 + 4 <= UI_DOCUMENT_NODES);
        let branch = format!("{section}{TREE_WINDOW_PATH_SEPARATOR}{key}");
        let view = ViewModel {
            tree_windows: vec![request(section.clone(), offset, rows), request(branch, 0, 12), request(history_key.clone(), offset, rows), request(report_index.clone(), offset, rows), request(report_branch, 30, 4)],
            ..ViewModel::new(Locale::En, Terminology::Native)
        };
        let rendered = render_mesh_panel(&context, &model, &TreeWindows::for_body(&view, &body)).expect("late viewport");
        assert_eq!(section_extent(find(&rendered, &section).unwrap()), (count as u32, offset));
        assert_eq!(section_extent(find(&rendered, &history_key).unwrap()), (count as u32, offset));
        assert!(find(&rendered, &format!("{prefix}.adaptive-history.pass.{}", count - 1)).is_some());
        assert!(find(&rendered, &format!("{prefix}.adaptive-history.stop")).is_some());
        assert_eq!(section_extent(find(&rendered, &report_index).unwrap()), (count as u32, offset));
        let singularity = find(&rendered, &format!("{last_report}.singularity.23")).expect("last report singularity");
        let Component::TreeItem(detail) = &singularity.component else { panic!("singularity must be a readable tree row") };
        assert_eq!(detail.description.as_ref().map(|value| value.as_str()), Some("(23, 1)  Mesh Size 0.100"));
        assert!(find(&rendered, &format!("{last_report}.singularity.0")).is_none());
        assert!(find(&rendered, &format!("{prefix}.size.override-00")).is_none());
        assert!(find(&rendered, &format!("{prefix}.add.point.control")).is_some());
        assert!(nodes(&rendered) + 4 <= UI_DOCUMENT_NODES);
        for field in fixture["editable"].as_array().unwrap().iter().map(|field| field.as_str().unwrap()).chain((dimension == 3).then_some("z")) {
            let field = if dimension == 3 && field == "target-region" { "target-solid" } else { field };
            let id = format!("{key}.{field}{}", if field == "remove" { "" } else { ".control" });
            let control = find(&rendered, &id).unwrap_or_else(|| panic!("missing {id}"));
            let expected = if field == "remove" { "removeMeshSize" } else { "patchMeshSize" };
            let (command, args) = match &control.component {
                Component::TreeItem(props) => {
                    let target = props.target.as_ref().expect("activated tree row");
                    (target.activation.as_ref().map(|verb| verb.as_str()), target.args.as_ref())
                }
                _ => {
                    let binding = control.bindings.iter().next().expect("inline control binding");
                    let args = match binding.args.as_ref() {
                        Some(semio_ui_contract::UiValue::Map(args)) => Some(args),
                        _ => None,
                    };
                    (Some(binding.action.name.as_str()), args)
                }
            };
            assert_eq!(command, Some(expected), "{id}");
            assert!(args.expect("exact override args").iter().any(|(key, value)| {
                key.as_str() == "id" && matches!(value, semio_ui_contract::UiValue::Text(value) if value.as_str() == last)
            }), "{id}");
        }
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(rendered)).expect("retained projection");
        assert!(projection.contains(&key));
    }
}


#[test]
fn reference_capacity_preserves_the_exact_identifier() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mint = |name: &str, values| Ok((ActionId::try_v1("fem-window-test", name).unwrap(), Some(values)));
    let context = MeshPanelContext { prefix: "mesh-window-test", labels: fem_mesh_labels(Locale::En), mint: &mint, window_id: None };
    let options = (0..semio_plugin::REFERENCE_SELECT_ITEMS_MAX).map(|index| (format!("node-{index:02}"), format!("Node {index}"))).collect();
    let targets = [MeshTargetChoices { kind: MeshTargetKind::Node, options }];
    let size = MeshSizeView { id: "override-01".into(), kind: MeshTargetKind::Node, target_id: "exact-target".into(), at: Vec::new(), size: 0.125, radius: None };
    let controls = mesh_size_inspection_rows(&context, &size, &targets, 2).expect("target remains editable");
    let inspector = semio_plugin::PanelTreeBuilder::new("mesh-window-target-inspector").unwrap()
        .section("mesh-window-test-selection", None, true, controls).unwrap().build().unwrap();
    let input_id = "mesh-window-test.size.override-01.target-id.control";
    let editable_input = find(&inspector, input_id).is_some_and(|node| matches!(node.component, Component::Input(_)));
    let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(inspector)).unwrap();
    assert!(editable_input, "full picker must present an exact identifier input");
    assert!(projection.contains("exact-target"));
}
