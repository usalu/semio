use crate::PlaybookSpec;
use semio_plugin::app::{TreeWindowKit, WindowKit};
use crate::viewer::playbook::modes::view::windows::steps::*;
use crate::playbook::{PlaybookBlock, PlaybookStep};

fn spec_with_steps(title: Option<&str>, steps: Vec<PlaybookStep>) -> crate::PlaybookSpec {
    crate::PlaybookSpec { schema: "playbook.program".into(), id: "playbook".into(), version: "1".into(), title: title.map(str::to_string), steps }
}

fn sample_block(id: &str, label: &str, kind: &str) -> PlaybookBlock {
    PlaybookBlock {
        id: id.into(),
        label: label.into(),
        kind: kind.into(),
        description: None,
        required: None,
        placeholder: None,
        default: None,
        min: None,
        max: None,
        step: None,
        unit: None,
        text: None,
        options: None,
        fields: None,
        schema: None,
        src: None,
        accept: None,
        example_id: None,
        params: None,
        condition: None,
        rules: None,
        appearance: None,
        allow_other: None,
        rows: None,
        alt: None,
        expression: None,
        score: None,
    }
}

/// 🪟️ A windowed tree carries `BuiltChildren`, which refuses a direct `serde` walk ("requires retained
/// page transport"), so every assertion here reads the projected body the host actually receives.
fn projected_body(node: semio_plugin::BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the steps tree")
}

#[semio_framework_async_macros::async_test]
async fn definition_restamps_the_tree_window_kit_with_this_windows_own_id_and_body_key() {
    let definition = definition();
    assert_eq!(definition.id, PLAYBOOK_VIEW_WINDOW_STEPS);
    assert_eq!(definition.body_key, PLAYBOOK_VIEW_BODY_STEPS);
    assert_eq!(definition.surface_kind, TreeWindowKit::window_kind().surface_kind, "restamping the id/body-key must not change the underlying surface shape");
}

#[semio_framework_async_macros::async_test]
async fn render_nests_every_blocks_label_and_kind_under_its_own_step() {
    let step = PlaybookStep { id: "s1".into(), title: "Intro".into(), description: None, blocks: vec![sample_block("b1", "Name", "text")], condition: None };
    let spec = spec_with_steps(Some("Recipe"), vec![step]);
    let node = render(&spec, &semio_plugin::TreeWindows::unhosted()).expect("steps tree");
    let json = projected_body(node);
    assert!(json.contains("Intro"), "step title must appear as a root node label: {json}");
    assert!(json.contains("Name (text)"), "block label+kind must appear as a leaf node label: {json}");
}

#[semio_framework_async_macros::async_test]
async fn render_falls_back_to_the_step_id_when_the_title_is_empty() {
    let step = PlaybookStep { id: "s1".into(), title: String::new(), description: None, blocks: Vec::new(), condition: None };
    let spec = spec_with_steps(None, vec![step]);
    let node = render(&spec, &semio_plugin::TreeWindows::unhosted()).expect("steps tree");
    let json = projected_body(node);
    assert!(json.contains("\"s1\""), "an empty step title must fall back to the step id: {json}");
}

//#region 🪟️WindowLaws

/// 🌬️ A container's window identity is its PATH — the enclosing windowed containers' keys, outermost
/// first, then its own key — joined by `TREE_WINDOW_PATH_SEPARATOR`. Every node of a `TreeWindowKit`
/// body sits under the kit's one root section, so a host request names that section first.
fn window_path(keys: &[&str]) -> String {
    let mut path = format!("{}-root", TreeWindowKit::KIND_ID);
    for key in keys {
        path.push_str(semio_plugin::TREE_WINDOW_PATH_SEPARATOR);
        path.push_str(key);
    }
    path
}
use semio_plugin::{TreeWindowRequest, TreeWindows, ViewModel};

/// 👁️ The viewport the host reports for these laws. Deliberately small: a first paint is priced in
/// real `UiValue` argument-arena credit, shared process-wide, and a law that materialised a full
/// 48-row viewport starved the sibling panel tests running beside it.
const MEASURED_VIEWPORT_ROWS: u32 = 4;

/// 🧱️ A recipe with far more blocks in one step than the 32 siblings this window used to refuse outright.
fn oversized_spec(blocks: usize) -> crate::PlaybookSpec {
    let step = PlaybookStep { id: "s1".into(), title: "Intro".into(), description: None, blocks: (0..blocks).map(|index| sample_block(&format!("b{index}"), &format!("Field {index}"), "text")).collect(), condition: None };
    spec_with_steps(Some("Recipe"), vec![step])
}

/// 🧍️ The window body exactly as the host reads it, for the host-known windows in `requests`.
fn window_body(spec: &crate::PlaybookSpec, requests: Vec<TreeWindowRequest>) -> String {
    let view = ViewModel { tree_windows: requests, tree_viewport_rows: Some(MEASURED_VIEWPORT_ROWS), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    projected_body(render(spec, &TreeWindows::for_body(&view, PLAYBOOK_VIEW_BODY_STEPS)).expect("steps tree"))
}

/// ⚖️ Law (a): a 300-block step renders — the step stamps its full extent and no `+N` appears.
#[test]
fn oversized_step_stamps_totals_and_never_a_continuation_row() {
    let json = window_body(&oversized_spec(300), Vec::new());
    assert!(json.contains("\"total\":300"), "the step stamps its full extent: {json}");
    assert!(!json.contains(".more"), "no continuation row survives: {json}");
    assert!(!json.contains("\"+"), "no `+N` label survives: {json}");
    assert!(json.matches("s1/b").count() <= MEASURED_VIEWPORT_ROWS as usize, "first paint materialises the measured viewport and stops: {json}");
}

/// 👣️ Law (b): a step the host closed stamps its total and materialises nothing.
#[test]
fn closed_step_stamps_total_and_materialises_no_blocks() {
    let json = window_body(&oversized_spec(300), vec![TreeWindowRequest { body_key: PLAYBOOK_VIEW_BODY_STEPS.into(), node_key: window_path(&["s1"]), open: Some(false), offset: 0, rows: 0 }]);
    assert!(json.contains("\"total\":300"), "a closed step still stamps its extent: {json}");
    assert!(!json.contains("s1/b"), "a closed step materialises no blocks: {json}");
}

/// 🏠️ Law (c): a host window materialises exactly `[offset, offset + rows)`, keyed by the raw block id.
#[test]
fn host_window_materialises_exactly_its_slice() {
    let json = window_body(&oversized_spec(300), vec![TreeWindowRequest { body_key: PLAYBOOK_VIEW_BODY_STEPS.into(), node_key: window_path(&["s1"]), open: Some(true), offset: 100, rows: 10 }]);
    assert!(json.contains("\"offset\":100"), "the step reports its offset: {json}");
    for index in 100..110 {
        assert!(json.contains(&format!("\"s1/b{index}\"")), "block {index} is inside the window: {json}");
    }
    assert!(!json.contains("\"s1/b99\""), "the block before the window stays out: {json}");
    assert!(!json.contains("\"s1/b110\""), "the block after the window stays out: {json}");
}

/// 🏞️ Law (d) for a read-only `TreeWindowKit` surface: no interaction domain, no pick granularity.
#[test]
fn steps_tree_binds_no_interaction_domain() {
    let json = window_body(&oversized_spec(4), Vec::new());
    assert!(!json.contains("interactionDomain"), "the steps tree binds no domain: {json}");
    assert!(!json.contains("granularity"), "the steps tree stamps no pick granularity: {json}");
}
//#endregion 🪟️WindowLaws
