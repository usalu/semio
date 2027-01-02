use crate::WAV_DIALECT;
use semio_plugin::ArtifactViewer;
use semio_plugin::Viewer;
use crate::viewer::wav::*;

#[semio_framework_async_macros::async_test]
async fn create_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_wav_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, WAV_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<WavViewer as ArtifactViewer>::DIALECT, WAV_DIALECT);
}

#[test]
fn viewer_declares_the_same_native_snapshot_export() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../✏️editor/🧪️tests/🧫️fixtures/📸️snapshot-export.json")).unwrap();
    let definition = create_wav_viewer();
    let command = definition.commands.iter().find(|command| command.id == law["action"].as_str().unwrap()).unwrap();
    for (argument, key) in [("outputPort", "port"), ("filename", "filename"), ("mediaType", "mediaType"), ("formatKind", "formatKind")] {
        assert_eq!(command.args.iter().find(|arg| arg.id == argument).unwrap().default.as_ref().and_then(|value| value.as_str()), law[key].as_str());
    }
    assert!(definition.io.ports.iter().any(|port| port.id == law["port"].as_str().unwrap()));
}
