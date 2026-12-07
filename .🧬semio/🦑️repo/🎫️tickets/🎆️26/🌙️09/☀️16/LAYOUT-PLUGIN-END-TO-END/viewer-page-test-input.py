from pathlib import Path

root = Path(__file__).resolve().parents[7]
tests = root / '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs'
source = tests.read_text()
marker = 'viewer_page_selection_is_concrete_and_window_scoped'
if marker in source:
    raise SystemExit('viewer page test already present')
source += '''\n#[test]
fn viewer_page_selection_is_concrete_and_window_scoped() {
    let law: serde_json::Value = serde_json::from_str(include_str!("page-cases.json")).unwrap();
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    snapshot.pages[0].id = law["pages"][0]["id"].as_str().unwrap().into();
    let mut second = snapshot.pages[0].clone();
    second.id = law["pages"][1]["id"].as_str().unwrap().into();
    second.name = "Contents".into();
    snapshot.pages.push(second);
    assert_eq!(viewer_page(&snapshot, "p2").map(|page| page.id.as_str()), Some("p2"));
    assert_eq!(viewer_page(&snapshot, "missing").map(|page| page.id.as_str()), Some(snapshot.pages[0].id.as_str()));
    assert!(matches!(viewer_page_command("setActivePage", Some(&semio_framework::dsl_value!({"value":"p2"}))).unwrap(), LayoutViewCommand::SetActivePage { page_id } if page_id == "p2"));
    assert!(viewer_page_command("setActivePage", None).is_err());
    let command = LayoutViewCommand::SetActivePage { page_id: "p2".into() };
    let view = semio_plugin::ViewModel {
        window_id: Some("preview-a".into()),
        window_instances: vec![
            semio_plugin::ViewWindowInstance { id: "preview-a".into(), window_kind_id: preview::WINDOW_KIND_ID.into() },
            semio_plugin::ViewWindowInstance { id: "preview-b".into(), window_kind_id: preview::WINDOW_KIND_ID.into() },
        ],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let emit = viewer_page_emit(&command, &snapshot, Some(&view), None).unwrap();
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(emit.window_config_mutations[0].window_id, "preview-a");
    assert!(emit.artifact_mutations.is_empty() && emit.config_mutations.is_empty() && emit.draft_mutations.is_empty());
    let bad = LayoutViewCommand::SetActivePage { page_id: "missing".into() };
    assert!(viewer_page_emit(&bad, &snapshot, Some(&view), None).is_err());
    assert!(viewer_page_emit(&command, &snapshot, None, None).is_err());
    let stale = semio_plugin::ViewModel { window_id: Some("gone".into()), ..view.clone() };
    assert!(viewer_page_emit(&command, &snapshot, Some(&stale), None).is_err());
    let bytes = protocol::OpBinary::encode_op(&command).unwrap();
    assert_eq!(<LayoutViewCommand as protocol::OpBinary>::decode_op(&bytes).unwrap(), command);
}
'''
tests.write_text(source)
