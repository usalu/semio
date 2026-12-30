"""⚖️ Appends the law that drives the editor's `pending_effects` after convergence with an edit and a generate preview attached and
expects no further run start. Usage: python3 converged-previews-law.py [tree ...]; a tree that already has the law is refused."""
import pathlib
import sys

HOME = pathlib.Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
LAWS = "✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs"
NAME = "a_converged_pair_of_previews_owes_no_further_run"
LAW = """
/// ⚖️ LAW: a converged document with an edit and a generate preview attached owes the host no further run: every later poll over
/// the same view asks for nothing, however often the shell refreshes.
#[semio_framework_async_macros::async_test]
async fn a_converged_pair_of_previews_owes_no_further_run() {
    let _serial = crate::editor_domain::editor_laws::serial_execution::lock();
    let mut app = app_with_registry().await;
    let window = |id: &str, kind: &str| semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() };
    let roster = vec![
        window("procedural-main", semio_s_artifact_procedural_3d_mode_edit::windows::flow::GENERATION_3D_PLAY_WINDOW_MAIN),
        window("procedural-preview", semio_s_artifact_procedural_3d_mode_edit::windows::preview::GENERATION_3D_PLAY_WINDOW_PREVIEW),
        window("generation3d-generate-preview", semio_s_artifact_procedural_3d_mode_generate::windows::preview::GENERATION_3D_PLAY_WINDOW_GENERATE_PREVIEW),
    ];
    let view = semio_plugin::ViewModel { window_instances: roster, ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let view = view.for_window_instance("procedural-main").expect("flow window instance");
    let settled = context::drive_preview_run(&mut app, &view, &[]).await;
    assert_eq!(settled.state.as_deref(), Some("finalized"), "the preview converges: {settled:?}");
    for poll in 0..8 {
        let owed = context::owed_run_actions(&mut app, &view).await;
        assert!(owed.is_empty(), "poll {poll} asks for a run again although nothing changed: {owed:?}");
    }
}
"""

plans = []
for tree in [pathlib.Path(argument) for argument in sys.argv[1:]] or TREES:
    path = tree / LAWS
    text = path.read_text()
    if NAME in text or "app_with_registry().await" not in text:
        raise SystemExit(f"{path}: the law is there already or the file changed its shape")
    plans.append((path, text.rstrip("\n") + "\n" + LAW))
for path, text in plans:
    path.write_text(text)
print(f"added to {len(plans)} trees")
