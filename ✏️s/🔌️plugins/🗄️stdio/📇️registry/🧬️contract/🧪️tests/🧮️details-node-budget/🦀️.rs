//! 🧮️ A details body never presents more node records than the reconciler admits per surface (`SurfaceReconcileLimits::max_nodes`,
//! `UI_DOCUMENT_NODES`), whatever the document size and whatever windows the host files: the PDF editor's Details window faulted with
//! `nodes: 129 > max_nodes: 128`. Oracle: the presented node count is the reconciler's own census (`surface_subtree_cost`'s node
//! count is a plain traversal count), recomputed here independently.

use semio_framework_value::{DslValue, Number};
use semio_plugin::{BuiltNode, TreeWindowRequest, TreeWindows, ViewModel};
use semio_s_artifact_stdio_contract::editing::{render_snapshot_details_provider_revisioned, SnapshotDetailPathSegment, SnapshotDetailValue, SnapshotDetailsProvider, SNAPSHOT_DETAILS_BODY_KEY};
use semio_ui_contract as ui;
use semio_ui_locale::Locale;

/// 📊️ A PDF-shaped snapshot: many indirect objects, each holding a dictionary array and a kids array, beside a trailer object.
struct Document(DslValue, bool, usize);

impl Document {
    fn pdf(objects: usize, entries: usize, typed: bool, bulk: usize) -> Self {
        let entry = |object: usize, index: usize| DslValue::Object(vec![("key".into(), DslValue::String(format!("K{index}"))), ("value".into(), DslValue::String(format!("v{object}.{index}"))), ("flag".into(), DslValue::Bool(index % 2 == 0))]);
        let object = |object: usize| {
            DslValue::Object(vec![
                ("id".into(), DslValue::Number(Number::UInt(object as u64))),
                ("type".into(), DslValue::String("Page".into())),
                ("stream".into(), DslValue::String("BT /F1 12 Tf (x) Tj ET\n".repeat(bulk.min(400_000) / 22))),
                ("dict".into(), DslValue::Array((0..entries).map(|index| entry(object, index)).collect())),
                ("kids".into(), DslValue::Array((0..entries).map(|index| DslValue::Number(Number::UInt(index as u64))).collect())),
            ])
        };
        Self(DslValue::Object(vec![
            ("schema".into(), DslValue::String("stdio.pdf".into())),
            ("objects".into(), DslValue::Array((0..objects).map(object).collect())),
            ("trailer".into(), DslValue::Object((0..entries).map(|index| (format!("T{index}"), DslValue::String(format!("t{index}")))).collect())),
        ]), typed, bulk)
    }

    fn tree(depth: usize, branch: usize, typed: bool) -> Self {
        fn node(depth: usize, branch: usize, label: usize) -> DslValue {
            let kids = if depth == 0 { Vec::new() } else { (0..branch).map(|index| node(depth - 1, branch, label * branch + index)).collect() };
            DslValue::Object(vec![("name".into(), DslValue::String(format!("Pages{label}"))), ("count".into(), DslValue::Number(Number::UInt(label as u64))), ("kids".into(), DslValue::Array(kids))])
        }
        Self(node(depth, branch, 0), typed, 0)
    }

    fn at(&self, path: &[SnapshotDetailPathSegment]) -> Option<&DslValue> {
        path.iter().try_fold(&self.0, |value, segment| match (value, segment) {
            (DslValue::Object(entries), SnapshotDetailPathSegment::Key(key)) => entries.iter().find(|(candidate, _)| candidate == key).map(|(_, value)| value),
            (DslValue::Array(items), SnapshotDetailPathSegment::Index(index)) => items.get(*index),
            _ => None,
        })
    }
}

impl SnapshotDetailsProvider for Document {
    fn value(&self, path: &[SnapshotDetailPathSegment]) -> Option<SnapshotDetailValue> {
        Some(match self.at(path)? {
            DslValue::Null => SnapshotDetailValue::Null,
            DslValue::Bool(value) => SnapshotDetailValue::Bool(*value),
            DslValue::Number(value) => SnapshotDetailValue::Number(*value),
            DslValue::String(value) => SnapshotDetailValue::String(value.clone()),
            DslValue::Array(_) => SnapshotDetailValue::Array,
            DslValue::Object(_) => SnapshotDetailValue::Object,
            DslValue::Bytes(bytes) => SnapshotDetailValue::Bytes { len: bytes.len() },
        })
    }

    fn child_count(&self, path: &[SnapshotDetailPathSegment]) -> usize {
        match self.at(path) {
            Some(DslValue::Array(items)) => items.len(),
            Some(DslValue::Object(entries)) => entries.len(),
            _ => 0,
        }
    }

    fn object_key(&self, path: &[SnapshotDetailPathSegment], index: usize) -> Option<String> {
        match self.at(path)? {
            DslValue::Object(entries) => entries.get(index).map(|(key, _)| key.clone()),
            _ => None,
        }
    }

    fn allows_untyped_creation(&self, _path: &[SnapshotDetailPathSegment]) -> bool {
        !self.1
    }

    fn creation_template(&self, path: &[SnapshotDetailPathSegment], collection_item: bool) -> Option<DslValue> {
        (self.1 && collection_item && matches!(self.at(path)?, DslValue::Array(_))).then(|| DslValue::Object(vec![("key".into(), DslValue::String(String::new())), ("flag".into(), DslValue::Bool(false))]))
    }

    fn has_source(&self) -> bool {
        true
    }

    fn source(&self) -> Option<String> {
        Some("%PDF-1.7 ".repeat(self.2 / 9))
    }

    fn allows_collection_insert(&self, path: &[SnapshotDetailPathSegment]) -> bool {
        matches!(self.at(path), Some(DslValue::Array(_) | DslValue::Object(_)))
    }
}

/// 🧾️ The node records of a presented body, counted by plain traversal.
fn presented_nodes(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(presented_nodes).sum::<usize>()
}

/// 🔑️ The window paths of every windowed container: its enclosing windowed containers' keys, outermost first, joined by the path separator.
fn window_paths(node: &BuiltNode, parent: &str, paths: &mut Vec<String>) {
    let windowed = match &node.component {
        ui::Component::TreeSection(props) => props.window.is_some(),
        ui::Component::TreeItem(props) => props.window.is_some(),
        _ => false,
    };
    let own = if windowed {
        let path = if parent.is_empty() { node.key.as_str().to_owned() } else { [parent, node.key.as_str()].join(ui::TREE_WINDOW_PATH_SEPARATOR) };
        paths.push(path.clone());
        path
    } else {
        parent.to_owned()
    };
    for child in node.children.iter() {
        window_paths(child, &own, paths);
    }
}

/// 🧹️ Returns every queued built page to the arena, as the reactor's retirement pump does.
fn drain() {
    for _ in 0..4_000_000 {
        if ui::close_built_node_page_one() {
            return;
        }
    }
    panic!("the arena retirement queue did not settle");
}

#[test]
fn a_details_body_never_presents_more_nodes_than_the_reconciler_admits() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    for (objects, entries, typed, bulk) in [(8, 4, false, 0), (40, 12, true, 0), (200, 30, false, 0), (200, 30, true, 0), (12, 4, false, 4_000), (40, 6, true, 40_000), (40, 6, false, 400_000)].into_iter().chain([200_000usize, 600_000, 1_000_000, 1_400_000, 2_000_000, 2_600_000, 3_200_000, 3_900_000, 4_500_000].into_iter().map(|source| (6, 3, true, source))) {
        for locale in [Locale::En, Locale::De] {
            let document = Document::pdf(objects, entries, typed, bulk);
            let render = |windows: &TreeWindows<'_>| render_snapshot_details_provider_revisioned(&document, ui::UiPublicationRevision(1), locale, "s.stdio.pdf@1.7/*#editor", windows).unwrap_or_else(|error| panic!("{objects}x{entries}: {} {}", error.code, error.message));
            let mut tree = render(&TreeWindows::unhosted());
            assert!(presented_nodes(&tree) <= ui::UI_DOCUMENT_NODES, "{objects}x{entries} typed={typed} bulk={bulk} unhosted: {} nodes against {}", presented_nodes(&tree), ui::UI_DOCUMENT_NODES);
            for (stride, rows, offset) in [(1, u32::MAX, 0), (1, 30, 0), (1, 30, 7), (2, 5, 0), (3, 30, 0), (5, u32::MAX, 3), (1, 1, 0)] {
                for pass in 0..3 {
                    let mut paths = Vec::new();
                    window_paths(&tree, "", &mut paths);
                    drop(tree);
                    drain();
                    let view = ViewModel {
                        tree_windows: paths.into_iter().enumerate().filter(|(index, _)| index % stride == 0).map(|(_, node_key)| TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset, rows }).collect(),
                        tree_viewport_rows: Some(rows.min(60)),
                        ..ViewModel::new(locale, semio_ui_locale::Terminology::Native)
                    };
                    tree = render(&TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY));
                    assert!(presented_nodes(&tree) <= ui::UI_DOCUMENT_NODES, "{objects}x{entries} typed={typed} bulk={bulk} stride={stride} rows={rows} offset={offset} pass {pass}: {} nodes against {}", presented_nodes(&tree), ui::UI_DOCUMENT_NODES);
                }
            }
            drop(tree);
            drain();
        }
    }
}

#[test]
fn a_deep_details_tree_never_presents_more_nodes_than_the_reconciler_admits() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    for (depth, branch, typed) in [(5, 3, false), (5, 3, true), (3, 8, true), (7, 2, false)] {
        for locale in [Locale::En, Locale::De] {
            let document = Document::tree(depth, branch, typed);
            let render = |windows: &TreeWindows<'_>| render_snapshot_details_provider_revisioned(&document, ui::UiPublicationRevision(1), locale, "s.stdio.pdf@1.7/*#editor", windows).unwrap_or_else(|error| panic!("{depth}^{branch}: {} {}", error.code, error.message));
            for (rows, open_all) in [(u32::MAX, true), (30, true), (4, true), (30, false)] {
                let mut tree = render(&TreeWindows::unhosted());
                for pass in 0..(depth * 2 + 2) {
                    let mut paths = Vec::new();
                    window_paths(&tree, "", &mut paths);
                    drop(tree);
                    drain();
                    let view = ViewModel {
                        tree_windows: paths.into_iter().enumerate().filter(|(index, _)| open_all || index % 2 == 0).map(|(_, node_key)| TreeWindowRequest { body_key: SNAPSHOT_DETAILS_BODY_KEY.into(), node_key, open: Some(true), offset: 0, rows }).collect(),
                        tree_viewport_rows: Some(rows.min(60)),
                        ..ViewModel::new(locale, semio_ui_locale::Terminology::Native)
                    };
                    tree = render(&TreeWindows::for_body(&view, SNAPSHOT_DETAILS_BODY_KEY));
                    assert!(presented_nodes(&tree) <= ui::UI_DOCUMENT_NODES, "{depth}^{branch} typed={typed} rows={rows} open_all={open_all} pass {pass}: {} nodes against {}", presented_nodes(&tree), ui::UI_DOCUMENT_NODES);
                }
                drop(tree);
                drain();
            }
        }
    }
}
