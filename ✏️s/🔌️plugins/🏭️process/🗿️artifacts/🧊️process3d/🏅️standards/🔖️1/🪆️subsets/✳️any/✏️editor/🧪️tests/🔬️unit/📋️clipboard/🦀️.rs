//! 📋️ Native laws of the process-step clipboard: copy+paste duplicates steps with identical parameters, cut+paste moves them, and every verb is one undoable batch.

use super::*;
use semio_framework::kernel::{ClipboardError, PastePlacement};
use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_to_snapshot, Pose, ProcessWorkingScene};
use step::clipboard;

fn step_row(id: &str, label: &str, depth: f64) -> ProcessStep {
    ProcessStep { id: id.into(), label: label.into(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: 0.02, depth, pose: Pose::default() } }
}

fn base() -> Process3dSnapshot {
    let scene = ProcessWorkingScene {
        steps: vec![step_row("a", "A", 0.1), step_row("b", "B", 0.2), step_row("c", "C", 0.3)],
        ..Default::default()
    };
    process_working_scene_to_snapshot(&scene, Default::default())
}

fn ids(selected: &[&str]) -> Vec<String> {
    selected.iter().map(|id| id.to_string()).collect()
}

fn config(cursor: Option<usize>) -> Process3dConfig {
    Process3dConfig { resolved_up_to: cursor, ..Default::default() }
}

fn moved_back(measure: &ProcessMeasure) -> ProcessMeasure {
    let mut back = measure.clone();
    let ProcessMeasure::Drill { pose, .. } = &mut back else { panic!("drill fixture") };
    pose.position[0] -= clipboard::PASTE_OFFSET;
    back
}

fn labels(snapshot: &Process3dSnapshot) -> Vec<&str> {
    snapshot.step_payloads.iter().map(|step| step.label.as_str()).collect()
}

fn apply_batch(base: &Process3dSnapshot, mutations: &[Process3dMutation]) -> (Process3dSnapshot, Vec<Process3dMutation>) {
    use protocol::ColdMutation;
    let (mut document, mut undo) = (base.clone(), Vec::new());
    for mutation in mutations {
        undo.splice(0..0, mutation.inverse(&document).expect("inverse"));
        document = protocol::apply_mutation(&document, mutation).expect("valid mutation").0;
    }
    (document, undo)
}

fn undo_all(after: &Process3dSnapshot, undo: &[Process3dMutation]) -> Process3dSnapshot {
    undo.iter().fold(after.clone(), |document, mutation| protocol::apply_mutation(&document, mutation).expect("valid inverse").0)
}

/// 📋️ LAW: the editor declares a process-specific clipboard media type and its fragment carries the process clipboard schema.
#[test]
fn the_editor_declares_the_process_clipboard_media_type() {
    let media_type = <Process3dPlayApp as ArtifactEditor>::clipboard_media_type().expect("process3d declares a clipboard media type");
    let fragment = clipboard::copy_fragment(&base(), &ids(&["a"])).expect("copy");
    assert_eq!(fragment.media_type, media_type);
    assert_eq!(fragment.schema, "process.3d.clipboard.v1");
    assert_eq!(<Process3dPlayApp as ArtifactEditor>::clipboard_accepts(), vec![media_type]);
}

/// 🔗️ LAW: a viewer's complete timeline pastes through the editor with the same order and step parameters.
#[test]
fn viewer_copy_pastes_into_the_editor() {
    use semio_s_artifact_process_process3d_viewer::Process3dViewer;
    let source = base();
    let history = semio_plugin::HistoryView::empty();
    let cfg = semio_plugin::NoConfig::default();
    let state = Default::default();
    let emit = semio_plugin::app::viewer_copy_emit::<Process3dViewer>(&semio_plugin::ArtifactView::new(&source, &history), &semio_plugin::ConfigView { snapshot: &cfg, window: None }, &state).expect("viewer copy");
    let [semio_plugin::kernel::Effect::ClipboardWrite { fragment }] = emit.effects.as_slice() else { panic!("one clipboard write") };
    assert_eq!(Some(fragment.media_type), <Process3dPlayApp as ArtifactEditor>::clipboard_media_type());
    let paste = clipboard::paste_emit(&source, &config(None), fragment, &PastePlacement::default()).expect("editor paste");
    let (after, _) = apply_batch(&source, &paste.artifact_mutations);
    assert_eq!(labels(&after), ["A", "B", "C", "A", "B", "C"]);
    for (copy, original) in after.step_payloads[3..].iter().zip(&source.step_payloads) {
        assert_eq!((&copy.label, copy.enabled, &copy.origin), (&original.label, original.enabled, &original.origin));
        assert_eq!(moved_back(&copy.measure), original.measure);
        assert_ne!(copy.id, original.id);
    }
}

/// 📋️ LAW: copying nothing, or only non-step selections, copies nothing.
#[test]
fn copying_no_step_is_an_empty_selection() {
    assert!(matches!(clipboard::copy_fragment(&base(), &[]), Err(ClipboardError::EmptySelection)));
    assert!(matches!(clipboard::copy_fragment(&base(), &ids(&["stock", "machine:saw"])), Err(ClipboardError::EmptySelection)));
}

/// 📋️ LAW: copy+paste adds n steps after the cursor (the end when unset) with identical parameters but an offset pose under fresh unique ids, and moves a set cursor past them.
#[test]
fn copy_then_paste_adds_the_selected_steps_with_identical_parameters() {
    let snapshot = base();
    let fragment = clipboard::copy_fragment(&snapshot, &ids(&["c", "a"])).expect("copy");
    let at_end = clipboard::paste_emit(&snapshot, &config(None), &fragment, &PastePlacement::default()).expect("paste");
    let (after, _) = apply_batch(&snapshot, &at_end.artifact_mutations);
    assert_eq!(labels(&after), ["A", "B", "C", "A", "C"]);
    for (copy, original) in after.step_payloads[3..].iter().zip([&snapshot.step_payloads[0], &snapshot.step_payloads[2]]) {
        assert_eq!((&copy.label, copy.enabled, &copy.origin), (&original.label, original.enabled, &original.origin));
        assert_eq!(moved_back(&copy.measure), original.measure, "only the pose offset differs");
        assert_ne!(copy.measure, original.measure, "a pasted step never coincides with its source");
    }
    let unique: std::collections::HashSet<_> = after.step_payloads.iter().map(|step| step.id.clone()).collect();
    assert_eq!(unique.len(), 5, "pasted ids are fresh and distinct");
    assert!(at_end.config_mutations.is_empty(), "an unset cursor stays unset");
    let at_cursor = clipboard::paste_emit(&snapshot, &config(Some(1)), &fragment, &PastePlacement::default()).expect("paste at cursor");
    let (after, _) = apply_batch(&snapshot, &at_cursor.artifact_mutations);
    assert_eq!(labels(&after), ["A", "A", "C", "B", "C"]);
    assert_eq!(at_cursor.config_mutations, vec![Process3dConfigMutation::SetCursor(Process3dConfigSetCursor { value: Some(3) })]);
}

/// ✂️ LAW: cut+paste moves the steps: they return with identical parameters (the vacated slot is free) at the cursor and the step count is unchanged.
#[test]
fn cut_then_paste_moves_the_selected_steps() {
    let snapshot = base();
    let fragment = clipboard::copy_fragment(&snapshot, &ids(&["a"])).expect("copy");
    let cut = clipboard::cut_emit(&snapshot, &config(None), &ids(&["a"]));
    let (cut_document, _) = apply_batch(&snapshot, &cut.artifact_mutations);
    assert_eq!(labels(&cut_document), ["B", "C"]);
    let paste = clipboard::paste_emit(&cut_document, &config(Some(2)), &fragment, &PastePlacement::default()).expect("paste");
    let (moved, _) = apply_batch(&cut_document, &paste.artifact_mutations);
    assert_eq!(labels(&moved), ["B", "C", "A"]);
    assert_eq!(moved.step_payloads[2].measure, snapshot.step_payloads[0].measure, "the vacated slot takes the step back unshifted");
}

/// ↩️ LAW: cut and paste are each one batch whose inverse restores the document exactly, and cutting nothing emits nothing.
#[test]
fn cut_and_paste_are_single_undoable_batches() {
    let snapshot = base();
    let fragment = clipboard::copy_fragment(&snapshot, &ids(&["a", "b"])).expect("copy");
    let paste = clipboard::paste_emit(&snapshot, &config(Some(1)), &fragment, &PastePlacement::default()).expect("paste");
    let (pasted, undo) = apply_batch(&snapshot, &paste.artifact_mutations);
    assert_ne!(pasted, snapshot);
    assert_eq!(undo_all(&pasted, &undo), snapshot);
    let cut = clipboard::cut_emit(&snapshot, &config(Some(3)), &ids(&["a", "c", "stock"]));
    assert_eq!(cut.artifact_mutations.len(), 2);
    assert_eq!(cut.config_mutations, vec![Process3dConfigMutation::SetCursor(Process3dConfigSetCursor { value: Some(1) })]);
    let (cut_document, undo) = apply_batch(&snapshot, &cut.artifact_mutations);
    assert_eq!(cut_document.step_payloads.len(), 1);
    assert_eq!(undo_all(&cut_document, &undo), snapshot);
    assert!(clipboard::cut_emit(&snapshot, &config(None), &[]).artifact_mutations.is_empty());
}

/// 🧯️ LAW: a fragment of another schema or with malformed content is refused, never pasted.
#[test]
fn foreign_or_malformed_fragments_are_refused() {
    let snapshot = base();
    let mut fragment = clipboard::copy_fragment(&snapshot, &ids(&["a"])).expect("copy");
    fragment.dsl_text = "{".into();
    assert!(matches!(clipboard::paste_emit(&snapshot, &config(None), &fragment, &PastePlacement::default()), Err(ClipboardError::ParseFailed(_))));
    fragment.schema = "puzzle.2d.clipboard.v1".into();
    assert!(matches!(clipboard::paste_emit(&snapshot, &config(None), &fragment, &PastePlacement::default()), Err(ClipboardError::IncompatibleMediaType(_))));
}

/// 📋️ LAW: the reserved `paste` action of the mounted app inserts the fragment's steps through the document store.
#[semio_framework_async_macros::async_test]
async fn the_paste_action_publishes_the_pasted_steps() {
    use semio_framework_value::ToValue;
    let mut app = context::app_with_registry();
    let before = app.snapshot().expect("snapshot").step_payloads.len();
    let source = app.snapshot().expect("snapshot");
    let fragment = clipboard::copy_fragment(&source, &ids(&[source.step_payloads[0].id.as_str()])).expect("copy");
    let args = DslValue::Object(vec![("fragment".into(), fragment.to_value())]);
    let (result, receipt) = context::settled_action(&mut app, "paste", Some(&args));
    let after = app.snapshot().expect("snapshot").step_payloads.len();
    assert_eq!(after, before + 1, "paste must add the step; output {:?}; diagnostics {:?}; receipt published a document mutation {}", result.output, result.diagnostics, context::published_a_document_mutation(&receipt));
}

/// 📌️ LAW: a placement position moves the pasted step onto it, a second paste of the same fragment never lands on the first.
#[test]
fn paste_honours_the_placement_position_and_never_coincides() {
    let snapshot = base();
    let fragment = clipboard::copy_fragment(&snapshot, &ids(&["b"])).expect("copy");
    let placement = PastePlacement { position: Some([1.0, 2.0, 3.0]), ..Default::default() };
    let placed = clipboard::paste_emit(&snapshot, &config(None), &fragment, &placement).expect("paste");
    let (after, _) = apply_batch(&snapshot, &placed.artifact_mutations);
    let ProcessMeasure::Drill { pose, .. } = &after.step_payloads[3].measure else { panic!("drill fixture") };
    assert_eq!(pose.position, [1.0, 2.0, 3.0]);
    let first = clipboard::paste_emit(&snapshot, &config(None), &fragment, &PastePlacement::default()).expect("paste");
    let (once, _) = apply_batch(&snapshot, &first.artifact_mutations);
    let second = clipboard::paste_emit(&once, &config(None), &fragment, &PastePlacement::default()).expect("paste again");
    let (twice, _) = apply_batch(&once, &second.artifact_mutations);
    assert_ne!(twice.step_payloads[4].measure, twice.step_payloads[3].measure);
    assert_ne!(twice.step_payloads[4].measure, twice.step_payloads[1].measure);
}
