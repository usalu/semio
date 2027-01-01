//! 🎒️ Host-owned native file picker handoff for a portable catalog.

use std::{future::Future, path::PathBuf, sync::{Arc, atomic::{AtomicU64, Ordering}}};
use semio_framework_async::CancelToken;
use semio_renderer_wgpu_shell_surfaces::ShellDetached;
use semio_framework::{ActionArgDef, manifest::ArgSchema};
use super::{
    ActionDescriptor, DocumentState, DslValue, FileOpenAnswer, FileOpenRefusal, OpenedFile,
    NativePickWitness, PendingFileOpen, PickedImport, PluginState,
};
use super::staged_doc_open__theme_file_import_and_accessibility::native_pick_paths;
use semio_framework_blob_folder::OwnedBlobSource;
use semio_renderer_wgpu_shell_surfaces::{NativeCatalogDocument, NativePickedCatalog};
use super::native_portable_catalog::{NativePortableCatalog, stage_native_catalog_owned_file, stage_native_catalog_path};

const CATALOG_EXTENSION: &str = ".puzzle-catalog.zip";
use semio_framework_deflate::zip_archive::bundle::portable_catalog::{BUFFERED_ARCHIVE_BYTES, STREAMED_ARCHIVE_BYTES};

fn catalog_limit(declared: Option<u32>, owned_current: bool) -> u32 {
    if owned_current { STREAMED_ARCHIVE_BYTES as u32 }
    else { declared.map_or(BUFFERED_ARCHIVE_BYTES as u32, |limit| limit.min(BUFFERED_ARCHIVE_BYTES as u32)) }
}
const CATALOG_ARG: &str = "fileCatalog";
const ASSETS_ARG: &str = "fileCatalogAssets";

/// 📊️ Carries one native pick's coalesced progress and cancellable I/O authority.
#[derive(Clone)]
pub struct NativeCatalogReadControl {
    cancel: CancelToken,
    progress: Arc<AtomicU64>,
}

impl NativeCatalogReadControl {
    fn new() -> Self { Self { cancel: CancelToken::root_now(), progress: Arc::new(AtomicU64::new(0)) } }

    fn snapshot(&self) -> u64 { self.progress.load(Ordering::Acquire) }

    pub fn is_cancelled(&self) -> bool { self.cancel.is_cancelled_now() }

    fn record(&self, completed: u64, total: u64) {
        let (Ok(completed), Ok(total)) = (u32::try_from(completed), u32::try_from(total)) else { return };
        if self.is_cancelled() || total == 0 || completed > total { return; }
        let current = (u64::from(total) << 32) | u64::from(completed);
        let Ok(prior) = self.progress.fetch_update(Ordering::AcqRel, Ordering::Acquire, |prior| {
            (prior == 0 || (prior >> 32 == u64::from(total) && prior < current)).then_some(current)
        }) else { return };
        if prior == 0 || u64::from(completed) * 100 / u64::from(total) != u64::from(prior as u32) * 100 / u64::from(total) {
            semio_renderer_wgpu_host_base::wake_host();
        }
    }
}

/// 📥️ Native catalog reading stays visible as one cancellable task until the result is delivered.
pub struct NativeCatalogReadTask {
    pub id: u64,
    pub owner: (String, u32),
    witness: Option<NativePickWitness>,
    document: Option<NativeCatalogDocument>,
    control: NativeCatalogReadControl,
    observed: u64,
    observed_cancelled: bool,
    answer: ShellDetached<PickedImport>,
}

impl NativeCatalogReadTask {
    pub fn progress(&self) -> (u32, Option<u32>) {
        let value = self.control.snapshot();
        (value as u32, (value != 0).then_some((value >> 32) as u32))
    }
    pub fn is_cancelled(&self) -> bool { self.control.is_cancelled() }

    fn matches_document(&self, current: Option<&NativeCatalogDocument>) -> bool {
        self.document.as_ref() == current && self.witness.as_ref().is_none_or(NativePickWitness::is_live)
    }

    fn finish(&self, mut picked: PickedImport, current: Option<&NativeCatalogDocument>) -> Option<PickedImport> {
        if self.owner != picked.owner || !self.matches_document(current) { return None; }
        if self.is_cancelled() {
            picked.opened.clear();
            picked.refusal = None;
            picked.native_catalog = None;
        }
        Some(picked)
    }
}

impl Drop for NativeCatalogReadTask {
    fn drop(&mut self) { self.control.cancel.cancel_now(); }
}

impl super::OpeningState {
    /// 🚦️ Queues one tracked catalog reader on the existing native I/O lane.
    pub fn can_start_native_catalog_read(&self) -> bool {
        self.native_catalog_reads.len() < 64 && self.import_transfer_next != u64::MAX
    }

    pub fn start_native_catalog_read<F, Work>(
        &mut self, owner: (String, u32), witness: Option<NativePickWitness>, document: Option<NativeCatalogDocument>, work: F,
    ) -> bool
    where F: FnOnce(NativeCatalogReadControl) -> Work, Work: Future<Output = PickedImport> + Send + 'static {
        if !self.can_start_native_catalog_read() { return false; }
        let id = self.import_transfer_next;
        let Some(next) = id.checked_add(1) else { return false };
        self.import_transfer_next = next;
        let control = NativeCatalogReadControl::new();
        let answer = ShellDetached::spawn_io_waking(work(control.clone()));
        self.native_catalog_reads.push(NativeCatalogReadTask { id, owner, witness, document, control, answer, observed: 0, observed_cancelled: false });
        true
    }

    pub fn cancel_native_catalog_read(&self, id: u64) -> bool {
        let Some(task) = self.native_catalog_reads.iter().find(|task| task.id == id) else { return false };
        task.control.cancel.cancel_now();
        semio_renderer_wgpu_host_base::wake_host();
        true
    }

    pub fn native_catalog_read_owes_frame(&self) -> bool {
        self.native_catalog_reads.iter().any(|task|
            task.control.snapshot() != task.observed || task.is_cancelled() != task.observed_cancelled
                || task.answer.answer.try_lock().is_ok_and(|answer| answer.is_some()))
    }

    pub fn observe_native_catalog_reads(
        &mut self, mut current: impl FnMut(&(String, u32)) -> Option<NativeCatalogDocument>,
    ) -> bool {
        let mut changed = false;
        self.native_catalog_reads.retain_mut(|task| {
            if !task.matches_document(current(&task.owner).as_ref()) {
                changed = true;
                return false;
            }
            let progress = task.control.snapshot();
            let cancelled = task.is_cancelled();
            changed |= progress != task.observed || cancelled != task.observed_cancelled;
            task.observed = progress;
            task.observed_cancelled = cancelled;
            true
        });
        changed
    }

    pub fn take_native_catalog_read(
        &mut self, current: impl FnOnce(&(String, u32)) -> Option<NativeCatalogDocument>,
    ) -> Option<(u64, Option<PickedImport>)> {
        let (index, picked) = self.native_catalog_reads.iter().enumerate()
            .find_map(|(index, task)| task.answer.take().map(|picked| (index, picked)))?;
        let task = self.native_catalog_reads.remove(index);
        let document = current(&task.owner);
        Some((task.id, task.finish(picked, document.as_ref())))
    }
}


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

fn native_pick_is_current(witness: Option<&super::NativePickWitness>) -> bool {
    witness.is_none_or(super::NativePickWitness::is_live)
}

fn cancelled_native_import(request: PendingFileOpen) -> PickedImport {
    let PendingFileOpen { owner, controller_id, import_action, args, multiple, .. } = request;
    PickedImport { owner, controller_id, import_action, opened: Vec::new(), args, multiple, refusal: None, native_catalog: None }
}

/// 📤️ Selects native files off the shell thread and prepares their import dispatch.
pub async fn request_native_action_import(
    request: PendingFileOpen, schema: Option<String>, witness: Option<super::NativePickWitness>, destination: Option<NativeCatalogDocument>,
    progress: Option<NativeCatalogReadControl>,
) -> PickedImport {
    if !native_pick_is_current(witness.as_ref()) || progress.as_ref().is_some_and(NativeCatalogReadControl::is_cancelled) { return cancelled_native_import(request); }
    let (paths, extensions) = native_pick_paths(&request.accept, request.multiple).await;
    read_native_action_import(paths, extensions.first().map(String::as_str), request, schema.as_deref(), witness.as_ref(), destination, progress.as_ref())
}

/// 🛬️ Opens a picked or dropped path under its exact command contract and current witness.
pub fn read_native_action_import(
    paths: Vec<PathBuf>, extension: Option<&str>, request: PendingFileOpen, schema: Option<&str>,
    witness: Option<&super::NativePickWitness>, destination: Option<NativeCatalogDocument>, progress: Option<&NativeCatalogReadControl>,
) -> PickedImport {
    let cancelled = || !native_pick_is_current(witness) || progress.is_some_and(NativeCatalogReadControl::is_cancelled);
    if cancelled() { return cancelled_native_import(request); }
    let mut result = read_native_action_import_guarded(paths, extension, request, schema, destination, witness.is_some(), &cancelled, progress);
    if cancelled() { result.opened.clear(); result.refusal = None; result.native_catalog = None; }
    result
}

fn read_native_action_import_guarded(
    paths: Vec<PathBuf>, extension: Option<&str>, request: PendingFileOpen, schema: Option<&str>,
    destination: Option<NativeCatalogDocument>, witnessed: bool, cancelled: &dyn Fn() -> bool,
    progress: Option<&NativeCatalogReadControl>,
) -> PickedImport {
    let PendingFileOpen { owner, controller_id, read_as, import_action, args, multiple, max_file_bytes, .. } = request;
    let mut args = if schema.is_some() { without_catalog_args(args) } else { args };
    let destination = destination.filter(|_| witnessed);
    let mut native_catalog = None;
    let FileOpenAnswer { opened, refusal } = match schema.zip(catalog_name(&paths, multiple)) {
        Some((schema, name)) => {
            let maximum = catalog_limit(max_file_bytes, destination.is_some());
            let mut observed = |done, total| { if let Some(progress) = progress { progress.record(done, total); } };
            let result = stage_catalog(&paths[0], maximum, schema, destination, cancelled, &mut observed)
                .and_then(|(catalog, custody)| catalog_file(name.clone(), schema, catalog, args.clone())
                    .map(|(file, bindings)| (file, bindings, custody)).map_err(|_| "import-failed"));
            match result {
                Ok((file, bindings, custody)) => {
                    args = Some(bindings);
                    native_catalog = custody;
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
    PickedImport { owner, controller_id, import_action, opened, args, multiple, refusal, native_catalog }
}

fn stage_catalog(
    path: &std::path::Path, maximum: u32, schema: &str, destination: Option<NativeCatalogDocument>, cancelled: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<(NativePortableCatalog, Option<NativePickedCatalog>), &'static str> {
    let Some(destination) = destination else {
        return stage_native_catalog_path(path, maximum, schema, cancelled, progress).map(|catalog| (catalog, None));
    };
    if cancelled() { return Err("import-cancelled"); }
    let staging = OwnedBlobSource::picker_parent().ok_or("import-failed")?;
    let mut file = semio_renderer_wgpu_native_archive::native_regular_file::open_regular_read(path).map_err(|_| "import-failed")?;
    let picked = stage_native_catalog_owned_file(&mut file, &staging, maximum, schema, cancelled, progress)?;
    Ok((picked.catalog, Some(NativePickedCatalog { destination, attachments: picked.attachments })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_open_import_actions;

    #[test]
    fn catalog_limits_require_both_current_witness_and_owned_destination() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️catalog-cap.json")).unwrap();
        let declared = law["declaredBytes"].as_u64().unwrap() as u32;
        let buffered = law["bufferedBytes"].as_u64().unwrap() as u32;
        let streamed = law["streamedBytes"].as_u64().unwrap() as u32;
        for (witness, destination) in [(false, false), (true, false), (false, true)] {
            assert_eq!(catalog_limit(Some(declared), witness && destination), declared);
            assert_eq!(catalog_limit(None, witness && destination), buffered);
        }
        assert_eq!(catalog_limit(Some(declared), true), streamed);
    }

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
    fn guarded_catalog_checks_size_and_cancellation_before_payload_io() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️native-pick-witness.json")).unwrap();
        let process = std::process::id();
        let drop_fixture = &fixture["droppedCatalog"];
        let suffix = drop_fixture["fileSuffix"].as_str().unwrap();
        let name = format!("semio-catalog-picker-{process}{suffix}");
        let path = std::env::temp_dir().join(&name);
        let file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap();
        struct Remove(std::path::PathBuf);
        impl Drop for Remove {
            fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); }
        }
        let _cleanup = Remove(path.clone());
        let maximum = u32::try_from(drop_fixture["maximumBytes"].as_u64().unwrap()).unwrap();
        file.set_len(drop_fixture["payloadBytes"].as_u64().unwrap()).unwrap();
        drop(file);
        let request = || PendingFileOpen {
            owner: (fixture["owner"].as_str().unwrap().into(), fixture["instance"].as_u64().unwrap() as u32),
            controller_id: "puzzle".into(), accept: ".zip".into(), import_action: "importSnapshot".into(),
            read_as: Some("dataUrl".into()), args: None, multiple: false, max_file_bytes: Some(maximum),
            vector_picture_maximum_pixels: None, pick_guarded: true,
        };
        let refused = read_native_action_import_guarded(vec![path.clone()], None, request(), Some("manifest"), None, false, &|| false, None);
        assert!(refused.opened.is_empty());
        let size = refused.refusal.unwrap();
        assert_eq!((size.notice, size.file.as_str(), size.maximum_bytes), ("import-size-limit", name.as_str(), Some(maximum)));
        let cancelled = read_native_action_import_guarded(vec![path.clone()], None, request(), Some("manifest"), None, false, &|| true, None);
        assert!(cancelled.opened.is_empty());
        assert_eq!(cancelled.refusal.unwrap().notice, "import-cancelled");

        let owner = request().owner;
        let mut schedule = super::super::PickSchedule::default();
        let sequence = schedule.allocate(&owner, true).unwrap();
        assert!(schedule.admit(&owner, &sequence));
        let current = schedule.capture_native_witness(&owner, &sequence).unwrap();
        let live_drop = read_native_action_import(vec![path.clone()], None, request(), Some("manifest"), Some(&current), None, None);
        assert_eq!(live_drop.refusal.unwrap().notice, "import-size-limit");
        let progress = NativeCatalogReadControl::new();
        progress.cancel.cancel_now();
        let cancelled = read_native_action_import(vec![path.clone()], None, request(), Some("manifest"), Some(&current), None, Some(&progress));
        assert!(cancelled.opened.is_empty() && cancelled.refusal.is_none() && cancelled.native_catalog.is_none());


        let _ = schedule.allocate(&owner, true).unwrap();
        let stale_drop = read_native_action_import(vec![path], None, request(), Some("manifest"), Some(&current), None, None);
        assert!(stale_drop.opened.is_empty());
        assert!(stale_drop.refusal.is_none());
    }

    #[test]
    fn native_catalog_trace_publishes_only_monotonic_live_progress() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/catalog-progress.json")).unwrap();
        let control = NativeCatalogReadControl::new();
        for row in law.as_array().unwrap() {
            if row["cancel"].as_bool() == Some(true) { control.cancel.cancel_now(); }
            control.record(row["done"].as_u64().unwrap(), row["total"].as_u64().unwrap());
            let observed = control.snapshot();
            assert_eq!(u64::from(observed as u32), row["accepted"].as_u64().unwrap());
            assert_eq!(observed >> 32, row["acceptedTotal"].as_u64().unwrap());
        }
    }

    #[test]
    fn native_catalog_completion_checks_the_original_witness_after_file_io() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/catalog-read-handoff.json")).unwrap();
        let owner = (law["plugin"].as_str().unwrap().to_owned(), law["instance"].as_u64().unwrap() as u32);
        let file = law["file"].as_str().unwrap();
        let mut schedule = super::super::PickSchedule::default();
        let sequence = schedule.allocate(&owner, true).unwrap();
        assert_eq!(sequence, law["pick"].as_str().unwrap());
        assert!(schedule.admit(&owner, &sequence));
        let original = schedule.capture_native_witness(&owner, &sequence).unwrap();
        let reply = |owner: (String, u32)| PickedImport {
            owner, controller_id: "catalog".into(), import_action: "importFile".into(),
            args: Some(super::super::pick_sequence_args(None, &sequence)),
            opened: vec![OpenedFile { name: file.into(), contents: "{}".into() }],
            multiple: false, refusal: None, native_catalog: None,
        };
        let document = NativeCatalogDocument { document: file.into(), binding_generation: law["binding"].as_u64().unwrap(), actor_generation: 2 };
        let row = |witness: NativePickWitness| NativeCatalogReadTask {
            id: 8, owner: owner.clone(), witness: Some(witness), document: Some(document.clone()), control: NativeCatalogReadControl::new(),
            observed: 0, observed_cancelled: false,
            answer: ShellDetached { answer: Arc::new(std::sync::Mutex::new(Some(reply(owner.clone())))) },
        };
        let ready = row(original.clone());
        assert!(ready.finish(reply((owner.0.clone(), owner.1 + 1)), Some(&document)).is_none());
        assert_eq!(ready.finish(reply(owner.clone()), Some(&document)).unwrap().opened.len(), 1);
        assert!(ready.finish(reply(owner.clone()), None).is_none());
        let replacement_mount = NativeCatalogDocument { binding_generation: law["replacementBinding"].as_u64().unwrap(), ..document.clone() };
        assert!(ready.finish(reply(owner.clone()), Some(&replacement_mount)).is_none());
        assert!(!ready.matches_document(Some(&replacement_mount)));

        ready.control.cancel.cancel_now();
        let cancelled = ready.finish(ready.answer.take().unwrap(), Some(&document)).unwrap();
        assert!(cancelled.opened.is_empty() && cancelled.refusal.is_none() && cancelled.native_catalog.is_none());
        assert_eq!(cancelled.args.as_ref().and_then(|args| args.get("pickSequence")).and_then(DslValue::as_str), Some(sequence.as_str()));

        let old_ready = row(original);
        schedule.retain_owners(|_| false);
        let replacement = schedule.allocate(&owner, true).unwrap();
        assert_eq!(sequence, replacement);
        assert!(schedule.admit(&owner, &replacement));
        assert!(old_ready.finish(old_ready.answer.take().unwrap(), Some(&document)).is_none());
        let current = row(schedule.capture_native_witness(&owner, &replacement).unwrap());
        assert_eq!(current.finish(current.answer.take().unwrap(), Some(&document)).unwrap().opened.len(), 1);
        let replaced_reader = row(schedule.capture_native_witness(&owner, &replacement).unwrap());
        let stopped = replaced_reader.control.clone();
        let mut readers = vec![replaced_reader];
        readers.retain(|task| task.matches_document(Some(&replacement_mount)));
        assert!(readers.is_empty() && stopped.is_cancelled());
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
