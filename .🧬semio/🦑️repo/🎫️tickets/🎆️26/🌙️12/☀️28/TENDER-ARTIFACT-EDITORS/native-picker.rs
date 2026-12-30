#[path="../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save/🧮️declaration.rs"]
mod declaration;
use declaration::NativeMediaDeclaration;
use semio_framework::{AppDefinition, SAVE_ARTIFACT_FILE_ACTION_ID};

#[test]
fn tender_desktop_declarations() {
    let descriptor: serde_json::Value = serde_json::from_slice(include_bytes!("../../../../../../../🌎️hub/🧩️compositions/📑️tender/🧩️component/🔣️.json")).unwrap();
    let mut count = 0;
    for app in descriptor["manifest"]["apps"].as_array().unwrap().iter().filter(|app| app["role"] == "editor") {
        let app: AppDefinition = serde_json::from_value(app.clone()).unwrap();
        let declaration = NativeMediaDeclaration::for_app(&app, SAVE_ARTIFACT_FILE_ACTION_ID).expect(&app.id);
        assert!(declaration.matches_path(declaration.filename().as_ref()));
        if app.id == "s.tender.sia@1/set#editor" {
            assert_eq!(declaration.extension(), Some("sia.zip"));
            assert_eq!(declaration.picker_extension(), Some("zip"));
            for name in ["tender.zip", ".sia.zip", "tender.xsia.zip", "tender.sia.zip.exe"] {
                assert!(!declaration.matches_path(name.as_ref()));
            }
            assert!(declaration.matches_path("Straße.2.SIA.ZIP".as_ref()));
        }
        if app.id == "s.tender.gaeb@1/x86#editor" {
            assert_eq!(declaration.extension(), Some("x86"));
            assert!(declaration.matches_path("Auftrag.X86".as_ref()));
            assert!(!declaration.matches_path("Auftrag.x86.xml".as_ref()));
        }
        count += 1;
    }
    assert_eq!(count, 10);
}

#[test]
fn rejects_disagreements_and_invalid_suffixes() {
    let descriptor: serde_json::Value = serde_json::from_slice(include_bytes!("../../../../../../../🌎️hub/🧩️compositions/📑️tender/🧩️component/🔣️.json")).unwrap();
    let editor = descriptor["manifest"]["apps"].as_array().unwrap().iter().find(|app| app["id"]=="s.tender.sia@1/set#editor").unwrap();
    let rejects = |value| {
        let app: AppDefinition = serde_json::from_value(value).unwrap();
        assert!(NativeMediaDeclaration::for_app(&app, SAVE_ARTIFACT_FILE_ACTION_ID).is_none());
    };
    for (action, field, invalid) in [
        ("openArtifactFile", "extension", serde_json::json!(".zip")),
        ("saveArtifactFile", "binary", serde_json::json!(false)),
        ("exportMediaFile", "filename", serde_json::json!("bill.zip")),
        ("exportMediaFile", "mediaType", serde_json::json!("application/json")),
    ] {
        let mut modified = editor.clone();
        let command = modified["commands"].as_array_mut().unwrap().iter_mut().find(|cmd|cmd["id"] == action).unwrap();
        command["args"].as_array_mut().unwrap().iter_mut().find(|arg|arg["id"] == field).unwrap()["default"] = invalid;
        rejects(modified);
    }
    for ext in [".sia..zip", ".sia_1.zip", "..zip", ".Δ.zip", ".sia.$zip"] {
        let mut modified = editor.clone();
        for cmd in modified["commands"].as_array_mut().unwrap() {
            if let Some(arg) = cmd["args"].as_array_mut().and_then(|args|args.iter_mut().find(|arg|arg["id"]=="extension")) {
                arg["default"] = ext.into();
            }
            if cmd["id"] == "exportMediaFile" {
                cmd["args"].as_array_mut().unwrap().iter_mut().find(|arg|arg["id"]=="filename").unwrap()["default"] = format!("tender{ext}").into();
            }
        }
        rejects(modified);
    }
    let mut missing = editor.clone();
    missing["io"]["ports"] = serde_json::json!([]);
    rejects(missing);
}
