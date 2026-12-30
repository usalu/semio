//! 🖱️ Selection law of the signature windows, stamped into the unit tests of every norm whose windows depend on the selection, once for the editor and once for the viewer: a window shows the selected entity whether the app sends its encoded address (`scope:1:…`) or a test its plain id, and two selected entities give two different windows, so a window that ignores the selection fails.

use crate::{interaction_domain_id, render_norm_viewer, NormViewerSurface};
use semio_s_plugin_norm_compliance::LiveRequest;

/// 🧾️ The document of the law and the windows it renders: the role, the collection of the entities and two ids whose windows differ.
pub struct SelectionCases<D> {
    pub document: D,
    pub windows: Vec<(&'static str, &'static str, [String; 2])>,
}

/// 🪟️ The view every window of the law is rendered in; its window id owns the retained evaluation.
pub fn law_view() -> semio_plugin::ViewModel {
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("selection-law".into());
    view
}

/// 🧾️ The projected text of a rendered window; the caller holds the arena it was built in.
pub fn projected(tree: semio_plugin::ComponentTree) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("the window projects")
}

/// ⚖️ Checks the law on the windows of the editor or the viewer; `render` gives the text of a body for the picked addresses.
pub fn assert_windows_follow<D>(variant: &str, viewer: bool, cases: &SelectionCases<D>, render: impl Fn(&str, &[String]) -> String) {
    assert!(!cases.windows.is_empty(), "{variant}: the law needs a window");
    for (role, collection, ids) in &cases.windows {
        let body = crate::blocks::body_key(variant, viewer, role);
        let shown = ids.each_ref().map(|id| render(&body, std::slice::from_ref(id)));
        assert_ne!(shown[0], shown[1], "{body} shows the same for {} and {}", ids[0], ids[1]);
        for (id, expected) in ids.iter().zip(&shown) {
            let address = crate::protocol::wire::encode_scoped_identity(&[*collection, id.as_str()]).expect("address");
            assert_eq!(&render(&body, std::slice::from_ref(&address)), expected, "{body} does not follow the encoded address {address}");
        }
    }
}

/// 👁️ The text of a viewer window through the shared [`render_norm_viewer`] with `picked` as the interaction selection of the norm.
pub fn viewer_window<V: NormViewerSurface>(document: &V::Snapshot, body: &str, picked: &[String]) -> String
where
    V::Config: Default,
    V::Transient: Default,
{
    use semio_plugin::app::{InteractionHoverState, InteractionView, PeerPresenceRoot};
    let mut state = crate::protocol::InteractionState::default();
    if !picked.is_empty() {
        state.selection.insert(interaction_domain_id(V::VARIANT), crate::protocol::DomainSelection { anchor_id: picked.first().cloned(), granularity: String::new(), ids: picked.to_vec() });
    }
    let (hover, peers, references) = (InteractionHoverState::default(), PeerPresenceRoot::EMPTY, std::collections::BTreeMap::new());
    let interaction = InteractionView::new(&state, &hover, &peers, &references);
    let (history, config, lane) = (semio_plugin::HistoryView::empty(), V::Config::default(), V::Transient::default());
    let _arena = crate::law_ui_arena();
    let tree = render_norm_viewer::<V>(body, &semio_plugin::ArtifactView::new(document, &history), &semio_plugin::ConfigView { snapshot: &config, window: None }, &law_view(), &semio_plugin::TransientView { snapshot: &lane, window: None }, &interaction).expect("the viewer renders").expect("a window");
    projected(tree)
}

/// ⏳️ Evaluates the document for the window of the law until every unit is done, so that no text differs by progress.
pub fn settle_viewer<V: NormViewerSurface>(document: &V::Snapshot) {
    let request = LiveRequest::painting(Some("selection-law"));
    let settled = (0..600).any(|_| {
        let pending = V::view_report(document, &request).pending().is_some();
        if pending {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        !pending
    });
    assert!(settled, "the evaluation of the {} document settles", V::VARIANT);
}

/// 👁️ Stamps the law into the viewer crate of a norm; `cases` is `fn() -> SelectionCases<Snapshot>`.
#[macro_export]
macro_rules! norm_viewer_selection_law {
    ($viewer:ty, cases = $cases:path) => {
        #[cfg(test)]
        #[test]
        fn the_viewer_signature_windows_follow_an_encoded_selection() {
            use $crate::selection_law;
            let cases = $cases();
            selection_law::settle_viewer::<$viewer>(&cases.document);
            selection_law::assert_windows_follow(<$viewer as $crate::NormViewerSurface>::VARIANT, true, &cases, |body, picked| selection_law::viewer_window::<$viewer>(&cases.document, body, picked));
        }
    };
}

/// ✏️ Stamps the law into the editor crate of a norm, over the `render_body` function every norm editor renders its windows with.
#[macro_export]
macro_rules! norm_editor_selection_law {
    ($app:ty, variant = $variant:expr, render = $render:path, cases = $cases:path) => {
        #[cfg(test)]
        #[test]
        fn the_editor_signature_windows_follow_an_encoded_selection() {
            use $crate::selection_law;
            let cases = $cases();
            let view = selection_law::law_view();
            let request = semio_s_plugin_norm_compliance::LiveRequest::painting(view.window_id.as_deref());
            let _ = <<$app as $crate::NormRetainedEditor>::Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&cases.document, &request);
            let (history, config, frame) = (semio_plugin::HistoryView::empty(), <$app as semio_plugin::ArtifactEditor>::Config::default(), $crate::LaneFrame::default());
            selection_law::assert_windows_follow($variant, false, &cases, |body, picked| {
                let _arena = $crate::law_ui_arena();
                selection_law::projected($render(body, &semio_plugin::ArtifactView::new(&cases.document, &history), &semio_plugin::ConfigView { snapshot: &config, window: None }, &view, picked, &frame).expect("the editor renders"))
            });
        }
    };
}

/// 🪜️ Stamps the reach law into the unit tests of an editor: every number of the default document, and of every further document of `documents`, has its field in the Properties window after at most three steps (select its row in the outliner, which lists the rows of the document's own lists; open one closed row or section; type). A number of a row nested in nested rows may take one open per nesting level instead of the one. Scrolling is no step: every level asks for the window its child stands in. `meta` is the field metadata of the norm.
#[macro_export]
macro_rules! norm_field_reach_law {
    ($app:ty, meta = $meta:path $(, documents = [$($document:expr),+ $(,)?])?) => {
        #[cfg(test)]
        #[test]
        fn every_number_of_the_default_document_has_a_field_within_three_steps() {
            use semio_framework_value::{DslValue, ToValue};
            use semio_plugin::{TreeWindowRequest, TREE_WINDOW_PATH_SEPARATOR};
            struct Leaf {
                path: String,
                owner: Option<String>,
                levels: Vec<(String, usize)>,
            }
            fn below(levels: &[(String, usize)], steps: &[(&str, usize)]) -> Vec<(String, usize)> {
                levels.iter().cloned().chain(steps.iter().map(|(id, at)| (id.to_string(), *at))).collect()
            }
            fn walk(path: &str, value: &DslValue, owner: &Option<String>, levels: &[(String, usize)], found: &mut Vec<Leaf>) {
                let section = $crate::inputs_section_id(path);
                match value {
                    DslValue::Object(fields) => {
                        let shown = fields.iter().map(|(name, field)| (if path.is_empty() { name.clone() } else { format!("{path}.{name}") }, field)).filter(|(child, _)| $crate::shown_in($crate::resolve_field_meta(child, Some($meta)), fields, $crate::Tier::Expert));
                        for (at, (child, field)) in shown.enumerate() {
                            let reached = below(levels, &[(&section, at)]);
                            match field {
                                DslValue::Number(_) => found.push(Leaf { path: child, owner: owner.clone(), levels: reached }),
                                _ => walk(&child, field, owner, &reached, found),
                            }
                        }
                    }
                    DslValue::Array(items) => {
                        for row in $crate::collection_rows(path, items, "") {
                            let listed = below(levels, &[(&section, row.index)]);
                            match row.value {
                                DslValue::Number(_) => found.push(Leaf { path: row.path.clone(), owner: owner.clone(), levels: listed }),
                                value => match $crate::row_address(&row).filter(|_| owner.is_none() && !path.contains('.')) {
                                    Some(address) => walk(&row.path, value, &Some(address), &[], found),
                                    None if owner.is_some() => walk(&row.path, value, owner, &below(&listed, &[(&format!("norm-outliner.{}", row.path), 0)]), found),
                                    None => walk(&row.path, value, owner, &listed, found),
                                },
                            }
                        }
                    }
                    _ => {}
                }
            }
            type Doc = <$app as semio_plugin::ArtifactEditor>::Snapshot;
            let body = standard().body_key($crate::StandardWindow::Properties, false);
            let mut unreachable = Vec::new();
            for (number, document) in [Doc::default() $($(, $document)+)?].iter().enumerate() {
                let mut leaves = Vec::new();
                walk("", &document.to_value(), &None, &[], &mut leaves);
                assert!(!leaves.is_empty(), "document {number} holds numbers");
                let request = semio_s_plugin_norm_compliance::LiveRequest::painting(Some("selection-law"));
                let _ = <<$app as $crate::NormRetainedEditor>::Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(document, &request);
                let (history, config, frame) = (semio_plugin::HistoryView::empty(), <$app as semio_plugin::ArtifactEditor>::Config::default(), $crate::LaneFrame::default());
                for leaf in &leaves {
                    let picked: Vec<String> = leaf.owner.iter().cloned().collect();
                    let has_field = |opened: &dyn Fn(usize) -> bool| {
                        let mut view = $crate::selection_law::law_view();
                        view.tree_viewport_rows = Some(32);
                        view.tree_windows = leaf.levels.iter().enumerate().map(|(level, (_, at))| TreeWindowRequest { body_key: body.into(), node_key: leaf.levels[..=level].iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>().join(&TREE_WINDOW_PATH_SEPARATOR.to_string()), open: opened(level).then_some(true), offset: (*at).try_into().expect("row offset"), rows: 8 }).collect();
                        let _arena = $crate::law_ui_arena();
                        let shown = $crate::selection_law::projected(render_body(body, &semio_plugin::ArtifactView::new(document, &history), &semio_plugin::ConfigView { snapshot: &config, window: None }, &view, &picked, &frame).expect("the editor renders"));
                        ["input", "stepper", "readonly", "select", "choices"].iter().any(|control| shown.contains(&format!("norm-inputs.{}.{control}\"", leaf.path)))
                    };
                    let nested_row = |level: usize| leaf.levels[level].0.starts_with("norm-outliner.");
                    if !has_field(&|_| false) && !(0..leaf.levels.len()).any(|one| has_field(&|level| level == one)) && !has_field(&nested_row) {
                        unreachable.push(format!("document {number}: {}", leaf.path));
                    }
                }
            }
            assert!(unreachable.is_empty(), "{} numbers have no field within three steps:\n{}", unreachable.len(), unreachable.join("\n"));
        }
    };
}
