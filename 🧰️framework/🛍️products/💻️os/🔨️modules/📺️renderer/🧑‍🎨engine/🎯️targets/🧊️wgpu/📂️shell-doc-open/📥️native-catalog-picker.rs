//! 🎒️ Host-owned native file picker handoff for a portable catalog.

use std::path::PathBuf;
use semio_framework::{ActionArgDef, manifest::ArgSchema};
use super::{
    ActionDescriptor, DocumentState, DslValue, FileOpenAnswer, FileOpenRefusal, OpenedFile,
    PendingFileOpen, PickedImport, PluginState,
};
use super::staged_doc_open__theme_file_import_and_accessibility::native_pick_paths;
use super::native_portable_catalog::{NativePortableCatalog, stage_native_catalog};

const CATALOG_EXTENSION: &str = ".puzzle-catalog.zip";
const CATALOG_LIMIT: u32 = 3 * 1024 * 1024;
const CATALOG_ARG: &str = "fileCatalog";
const ASSETS_ARG: &str = "fileCatalogAssets";

/// 📋️ Resolves the picker contract against the exact currently mounted command owner.
pub fn native_catalog_schema_for(
    docs: &DocumentState, plugins: &PluginState, owner: &(String, u32), controller_id: &str, action: &str,
) -> Option<String> {
    let descriptor = ActionDescriptor { controller_id: controller_id.into(), action: action.into(), args: None };
    let app = &docs.action_session_for_owner(&descriptor, plugins, Some((&owner.0, owner.1)))?.app;
    let command = app.commands.iter().chain(app.modes.iter().flat_map(|mode| &mode.commands)).find(|command| command.id == action)?;
    native_catalog_schema(&command.args).map(str::to_owned)
}

pub(super) fn native_catalog_schema(args: &[ActionArgDef]) -> Option<&str> {
    let ArgSchema::String { options, .. } = &args.iter().find(|arg| arg.id == CATALOG_ARG)?.schema else { return None };
    if !matches!(&args.iter().find(|arg| arg.id == ASSETS_ARG)?.schema, ArgSchema::String { .. }) { return None; }
    let [option] = options.as_slice() else { return None };
    (!option.value.is_empty() && option.value.len() <= 100).then_some(option.value.as_str())
}

fn catalog_name(paths: &[PathBuf], multiple: bool) -> Option<String> {
    let [path] = paths else { return None };
    if multiple { return None; }
    let name = path.file_name()?.to_string_lossy();
    let extension_start = name.len().checked_sub(CATALOG_EXTENSION.len())?;
    name.get(extension_start..)?.eq_ignore_ascii_case(CATALOG_EXTENSION).then(|| name.into_owned())
}

fn without_catalog_args(args: Option<DslValue>) -> Option<DslValue> {
    args.map(|args| match args {
        DslValue::Object(mut fields) => {
            fields.retain(|(key, _)| key != CATALOG_ARG && key != ASSETS_ARG);
            DslValue::Object(fields)
        }
        other => other,
    })
}

fn catalog_file(
    name: String, schema: &str, catalog: NativePortableCatalog, args: Option<DslValue>,
) -> Result<(OpenedFile, DslValue), serde_json::Error> {
    let assets = serde_json::to_string(&catalog.assets)?;
    let mut fields = match without_catalog_args(args) {
        Some(DslValue::Object(fields)) => fields,
        _ => Vec::new(),
    };
    fields.push((CATALOG_ARG.into(), DslValue::String(schema.into())));
    fields.push((ASSETS_ARG.into(), DslValue::String(assets)));
    Ok((OpenedFile { name, contents: catalog.manifest }, DslValue::Object(fields)))
}

/// 📤️ Selects native files off the shell thread and prepares their import dispatch.
fn native_pick_is_current(witness: Option<&super::NativePickWitness>) -> bool {
    witness.is_none_or(super::NativePickWitness::is_live)
}

fn cancelled_native_import(request: PendingFileOpen) -> PickedImport {
    let PendingFileOpen { owner, controller_id, import_action, args, multiple, .. } = request;
    PickedImport { owner, controller_id, import_action, opened: Vec::new(), args, multiple, refusal: None }
}

pub async fn request_native_action_import(request: PendingFileOpen, schema: Option<String>, witness: Option<super::NativePickWitness>) -> PickedImport {
    if !native_pick_is_current(witness.as_ref()) { return cancelled_native_import(request); }
    let (paths, extensions) = native_pick_paths(&request.accept, request.multiple).await;
    if !native_pick_is_current(witness.as_ref()) { return cancelled_native_import(request); }
    let cancelled = || !native_pick_is_current(witness.as_ref());
    let mut result = read_native_action_import_guarded(paths, extensions.first().map(String::as_str), request, schema.as_deref(), &cancelled);
    if cancelled() { result.opened.clear(); result.refusal = None; }
    result
}

/// 🛬️ Opens a picked or dropped path under its exact command contract before dispatch.
pub fn read_native_action_import(
    paths: Vec<PathBuf>, extension: Option<&str>, request: PendingFileOpen, schema: Option<&str>,
) -> PickedImport {
    read_native_action_import_guarded(paths, extension, request, schema, &|| false)
}

fn read_native_action_import_guarded(
    paths: Vec<PathBuf>, extension: Option<&str>, request: PendingFileOpen, schema: Option<&str>, cancelled: &dyn Fn() -> bool,
) -> PickedImport {
    let PendingFileOpen { owner, controller_id, read_as, import_action, args, multiple, max_file_bytes, .. } = request;
    let mut args = if schema.is_some() { without_catalog_args(args) } else { args };
    let FileOpenAnswer { opened, refusal } = match schema.zip(catalog_name(&paths, multiple)) {
        Some((schema, name)) => {
            let maximum = max_file_bytes.map_or(CATALOG_LIMIT, |limit| limit.min(CATALOG_LIMIT));
            let result = super::read_picked_file_guarded(&paths[0], Some(maximum), cancelled)
                .and_then(|bytes| stage_native_catalog(&bytes, schema, cancelled, &mut |_, _| {}).map_err(|error| {
                    super::debug_log(&format!("[TRACE] native catalog refused: {error}"));
                    "import-failed"
                }))
                .and_then(|catalog| catalog_file(name.clone(), schema, catalog, args.clone()).map_err(|_| "import-failed"));
            match result {
                Ok((file, bindings)) => {
                    args = Some(bindings);
                    FileOpenAnswer { opened: vec![file], refusal: None }
                }
                Err(notice) => FileOpenAnswer {
                    opened: Vec::new(),
                    refusal: Some(FileOpenRefusal { notice, file: name, maximum_bytes: Some(maximum) }),
                },
            }
        }
        None => super::read_file_open_answer_guarded(paths, extension, read_as.as_deref(), max_file_bytes, cancelled),
    };
    PickedImport { owner, controller_id, import_action, opened, args, multiple, refusal }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_open_import_actions;

    #[test]
    fn guarded_picker_refuses_a_superseded_sequence() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️native-pick-witness.json")).unwrap();
        let owner = (fixture["owner"].as_str().unwrap().to_owned(), fixture["instance"].as_u64().unwrap() as u32);
        let mut schedule = super::super::PickSchedule::default();
        let first = schedule.allocate(&owner, true).unwrap();
        assert!(schedule.admit(&owner, &first));
        let witness = schedule.capture_native_witness(&owner, &first).unwrap();
        assert!(native_pick_is_current(Some(&witness)));
        let _ = schedule.allocate(&owner, true).unwrap();
        assert!(!native_pick_is_current(Some(&witness)));
        assert!(native_pick_is_current(None));
    }

    #[test]
    fn catalog_input_is_an_exact_single_file_pick() {
        let catalog = PathBuf::from("Bracket.PUZZLE-CATALOG.ZIP");
        let archive = PathBuf::from("ordinary.zip");
        assert_eq!(catalog_name(std::slice::from_ref(&catalog), false).as_deref(), Some("Bracket.PUZZLE-CATALOG.ZIP"));
        assert!(catalog_name(std::slice::from_ref(&catalog), true).is_none());
        assert!(catalog_name(std::slice::from_ref(&archive), false).is_none());
        assert!(catalog_name(&[catalog, archive], false).is_none());
    }

    #[test]
    fn catalog_handoff_keeps_the_original_manifest_and_overwrites_request_bindings() {
        let input = r#"{"schema":"manifest","coordinate":-0.0}"#;
        let reference = format!("semio-blob:{}:1440388b", "a".repeat(64));
        let input_args = DslValue::Object(vec![
            ("pickSequence".into(), DslValue::String("7".into())),
            ("fileCatalog".into(), DslValue::String("other".into())),
            ("fileCatalogAssets".into(), DslValue::String("other".into())),
        ]);
        let parsed = NativePortableCatalog { manifest: input.into(), assets: [(0, reference.clone())].into() };
        let (file, args) = catalog_file("a.puzzle-catalog.zip".into(), "manifest", parsed, Some(input_args)).unwrap();
        let chunks = file_open_import_actions("puzzle", "importSnapshot", vec![file], false, Some(&args));
        let values = chunks[0].args.as_ref().unwrap();
        assert_eq!(values.get("payload").and_then(DslValue::as_str), Some(input));
        assert_eq!(values.get("pickSequence").and_then(DslValue::as_str), Some("7"));
        assert_eq!(values.get("fileCatalog").and_then(DslValue::as_str), Some("manifest"));
        let assets: std::collections::BTreeMap<usize, String> =
            serde_json::from_str(values.get("fileCatalogAssets").and_then(DslValue::as_str).unwrap()).unwrap();
        assert_eq!(assets.get(&0), Some(&reference));
    }
}
