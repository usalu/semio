//! 🧪️ Laws of the wgpu shell's remembered folder bindings (ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING, W2-C
//! follow-up 5): the shared `🧫️local-folder-bindings` corpus (event log, reconnect offer, folder name, copy), the native
//! lifecycle (attach → edit → restart → reattach restores rows and head; detach → restart → nothing), and the accessible
//! "Reconnect folder" band a failed reattach leaves — React's browser band, which a browser always shows — and the
//! browser build's folder door over the dev host's backbone route (shared corpus `🧫️wgpu-backbone-folder-door`).

use semio_renderer_wgpu_fixtures::shell::host_test_shell;
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_shell_doc_open::ShellDocumentOpenAnswer;
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_shell_surfaces::ShellDetached;
use semio_os_config::io::text::mutations::{decode_local_folders_config_mutation_json};
use super::*;
use semio_framework::kernel::{HistoryEntry, HistoryPatch};

//#region 🧰️Harness
const FOLDER_TEST_SCHEMA: &str = "s.test";

/// 🧹️ Hands every retained UI document of a retired shell back to the arena before the arena fixture closes.
fn retire_shell_documents(shell: &mut ShellState) {
    shell.docs.retire_documents_outside(&[], true, &mut shell.chrome).expect("window documents retire");
    shell.docs.retire_documents_outside(&[], false, &mut shell.chrome).expect("panel documents retire");
    let auxiliary = std::mem::take(&mut shell.docs.window_actions_documents).into_values().chain(std::mem::take(&mut shell.docs.window_search_documents).into_values()).chain(std::mem::take(&mut shell.docs.window_measures_documents).into_values()).collect::<Vec<_>>();
    for document in auxiliary {
        shell.docs.retire_one_surface_document(Some(document)).expect("auxiliary document retires");
    }
    shell.docs.drain_retained_document_arenas();
}

fn corpus() -> Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📎️local-folder-bindings/🔣️.json")).expect("the shared local-folder corpus parses")
}

fn binding_of(value: &Value) -> LocalFolderBinding {
    serde_json::from_value(value.clone()).expect("a corpus binding")
}

fn bindings_of(value: &Value) -> Vec<LocalFolderBinding> {
    value.as_array().expect("bindings").iter().map(binding_of).collect()
}

fn mutation_of(value: &Value) -> LocalFoldersConfigMutation {
    local_folders_mutation_of_value(value).unwrap_or_else(|| panic!("a corpus mutation: {value}"))
}

/// 🧪️ A fresh shell on the host fixture app, as a process boot would make it, sharing the law's preference slot.
fn booted_shell(document_id: Option<&str>) -> ShellState {
    let mut shell = host_test_shell();
    shell.docs.session.as_mut().expect("the host fixture holds a session").app.io.artifact_schema = FOLDER_TEST_SCHEMA.into();
    if let Some(document_id) = document_id {
        let session = shell.docs.session.clone().expect("the host fixture holds a session");
        let key = (session.plugin_id.clone(), session.instance_id);
        let request = shell.docs.app_document_identities.begin(key.clone()).expect("an identity request");
        assert!(shell.docs.app_document_identities.accept(&key, request, session.instance_id, Some(document_id.to_string())));
    }
    shell.history.ensure_local_folder_bindings();
    shell
}

fn session_binding(shell: &ShellState, document_id: &str, path: &str) -> LocalFolderBinding {
    let session = shell.docs.session.as_ref().expect("session");
    LocalFolderBinding { document_id: document_id.into(), plugin_id: session.plugin_id.clone(), app_id: session.app.id.clone(), folder: LocalFolderRef::Path { path: path.into() } }
}

fn scratch_folder(name: &str) -> std::path::PathBuf {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let dir = root.join(format!("wgpu-local-folders-{name}-{}-{:?}", std::process::id(), std::thread::current().id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    dir
}

thread_local! {
    static LOADED: std::cell::RefCell<Vec<protocol::DocumentArchivePack>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(not(target_arch = "wasm32"))]
static DETACHED_LOADED: std::sync::Mutex<Vec<protocol::DocumentArchivePack>> = std::sync::Mutex::new(Vec::new());

#[cfg(not(target_arch = "wasm32"))]
struct FolderFixture { instance: u32, expected: Vec<u8>, key: Option<protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadKey>, offset: usize, phase: u8 }
#[cfg(not(target_arch = "wasm32"))]
static FOLDER_FIXTURE: std::sync::Mutex<Option<FolderFixture>> = std::sync::Mutex::new(None);

#[cfg(not(target_arch = "wasm32"))]
fn folder_fixture_exchange(request: protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadRequest<'_>) -> Result<protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply, String> {
    use protocol::channel::archive_ingress::folder_archive_load::{FolderArchiveLoadAction as Action, FolderArchiveLoadReply as Reply};
    let mut slot = FOLDER_FIXTURE.lock().unwrap();
    let fixture = slot.as_mut().ok_or("folder fixture is absent")?;
    match request.action {
        Action::Begin { seal, document, schema } => {
            assert_eq!(fixture.phase, 0); assert_eq!(request.key.instance, fixture.instance); assert_eq!((request.key.activation, request.key.lifetime), (0, 0));
            assert!(request.key.operation().is_some()); assert_eq!((document, schema), ("doc-7", FOLDER_TEST_SCHEMA)); assert_eq!(seal.bytes, fixture.expected.len());
            fixture.key = Some(protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadKey { activation: 1, lifetime: 1, ..request.key }); fixture.phase = 1;
            Ok(Reply::Admitted { activation: 1, lifetime: 1 })
        }
        Action::Page { offset, bytes } => {
            assert_eq!(fixture.phase, 1); assert_eq!(Some(request.key), fixture.key); assert_eq!(offset as usize, fixture.offset);
            let end = fixture.offset.checked_add(bytes.len()).ok_or("folder fixture extent overflow")?;
            assert_eq!(fixture.expected.get(fixture.offset..end), Some(bytes)); fixture.offset = end;
            Ok(Reply::Received { through: u32::try_from(end).map_err(|_| "folder fixture extent overflow")? })
        }
        Action::Finish => { assert_eq!(fixture.phase, 1); assert_eq!(Some(request.key), fixture.key); assert_eq!(fixture.offset, fixture.expected.len()); fixture.phase = 2; Ok(Reply::Verified) }
        Action::Publish => { assert_eq!(fixture.phase, 2); assert_eq!(Some(request.key), fixture.key); fixture.phase = 3; Ok(Reply::Submitted) }
        Action::Cancel => { assert_eq!(Some(request.key), fixture.key); fixture.phase = 4; Ok(Reply::Closed) }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn folder_fixture_finish(instance: u32, operation: u64, cancelled: bool) -> Result<protocol::DocumentArchiveLoadOutcome, String> {
    let mut slot = FOLDER_FIXTURE.lock().unwrap(); let fixture = slot.as_mut().ok_or("folder fixture is absent")?;
    assert_eq!(fixture.phase, 3); assert_eq!(instance, fixture.instance); assert_eq!(Some(operation), fixture.key.and_then(|key| key.operation()));
    if cancelled { fixture.phase = 4; return Ok(protocol::DocumentArchiveLoadOutcome::Cancelled); }
    let archive = semio_framework_async::poll::resolve_ready(protocol::decode_document_archive_bytes(&fixture.expected)).map_err(|error| error.to_string())?;
    DETACHED_LOADED.lock().unwrap().push(archive); fixture.phase = 4; Ok(protocol::DocumentArchiveLoadOutcome::Ready)
}

#[cfg(not(target_arch = "wasm32"))]
fn detached_restored_program() -> semio_renderer_wgpu_program_bridge::ProgramFixtureDocument {
    semio_renderer_wgpu_program_bridge::ProgramFixtureDocument {
        load: |_, archive| { DETACHED_LOADED.lock().unwrap().push(archive.clone()); Ok(()) },
        folder_exchange: Some(folder_fixture_exchange),
        folder_finish: Some(folder_fixture_finish),
        ..restored_program()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn take_detached_folder(shell: &mut ShellState) -> Result<bool, String> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let opening = shell.opening.document_opening.as_ref().expect("folder opening");
        if let Some(answer) = opening.pending.as_ref().and_then(ShellDetached::take) {
            let ShellDocumentOpenAnswer::FolderRestored { result, custody_unresolved, .. } = answer.unwrap() else { panic!("folder answer") };
            assert!(!custody_unresolved);
            shell.opening.document_opening = None;
            return result;
        }
        assert!(std::time::Instant::now() < deadline, "detached folder restore did not answer");
        std::thread::yield_now();
    }
}

fn history_row(seq: u64) -> HistoryEntry {
    HistoryEntry { edit_id: Some(format!("e-{seq}")), applied: true, ..HistoryEntry::new(seq, "apply", LocalizedLabel::native("Apply", "Anwenden"), "mutation") }
}

fn program_archive() -> protocol::DocumentArchivePack {
    protocol::DocumentArchivePack { parent_pack: vec![7, 7, 7], parent_spr: vec![8], members: Vec::new() }
}

#[test]
fn a_background_instance_can_be_kept_without_replacing_the_current_session() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    TEST_BACKBONE_FOLDER_HOST.with(|host| *host.borrow_mut() = Default::default());
    let mut shell = booted_shell(Some("current"));
    let session = shell.docs.session.clone().unwrap();
    let program = shell.plugins.plugins.iter_mut().find(|entry| entry.plugin_id == session.plugin_id).unwrap();
    let mut fixture = restored_program();
    fixture.archive = |instance| Ok(protocol::DocumentArchivePack { parent_pack: instance.to_le_bytes().to_vec(), parent_spr: vec![8], members: Vec::new() });
    program.install_fixture_document(fixture);
    let background = session.instance_id + 1;
    semio_framework_async::block_on(semio_renderer_wgpu_shell_docs::write_instance_host_route_archive(program, background, "folder:///background", "other", FOLDER_TEST_SCHEMA)).unwrap();
    let bytes = TEST_BACKBONE_FOLDER_HOST.with(|host| host.borrow().0.get(&("folder:///background".into(), "other".into())).cloned()).unwrap();
    let archive = semio_framework_async::block_on(protocol::decode_document_archive_bytes(&bytes)).unwrap();
    assert_eq!(archive.parent_pack, background.to_le_bytes());
    assert_eq!(shell.docs.session.as_ref().unwrap().instance_id, session.instance_id);
    assert!(shell.sync.sync_backbone_uri.is_none());
    retire_shell_documents(&mut shell);
}

/// 🎬️ A program whose document doors answer from the archive the law restored: it records each loaded archive, hands
/// out its own archive `[7, 7, 7] / [8]`, and answers the history the archive holds — two rows, head `cp-2`.
fn restored_program() -> semio_renderer_wgpu_program_bridge::ProgramFixtureDocument {
    semio_renderer_wgpu_program_bridge::ProgramFixtureDocument {
        load: |_, archive| {
            LOADED.with(|loaded| loaded.borrow_mut().push(archive.clone()));
            Ok(())
        },
        archive: |_| Ok(program_archive()),
        history: |_| Ok(HistoryPatch { cursor: 2, upserts: vec![history_row(2), history_row(1)], current_checkpoint_id: Some("cp-2".into()), ..Default::default() }),
        #[cfg(not(target_arch = "wasm32"))]
        folder_exchange: None,
        #[cfg(not(target_arch = "wasm32"))]
        folder_finish: None,
    }
}
//#endregion 🧰️Harness

//#region 📚️Corpus
/// ⚖️ LAW (shared with React's `📎️local-folders`): the corpus's commits record exactly the changing mutations and fold to
/// its bindings, ending in its stored log; every stored log replays to its bindings (a log that does not read whole
/// reattaches nothing); every offer, folder name and line of copy is the corpus's in both locales.
#[test]
fn the_shared_local_folder_corpus_holds_on_wgpu() {
    let corpus = corpus();
    assert_eq!(corpus["schema"].as_str(), Some(LOCAL_FOLDERS_CONFIG_SCHEMA));
    let mut raw: Option<String> = None;
    for step in corpus["commits"]["steps"].as_array().expect("steps") {
        let name = step["name"].as_str().expect("name");
        let next = local_folders_log_after(raw.as_deref(), &mutation_of(&step["mutation"]));
        assert_eq!(next.is_some(), step["recorded"].as_bool().expect("recorded"), "{name}");
        if next.is_some() {
            raw = next;
        }
        assert_eq!(replay_local_folder_events(&local_folder_events_of_log(raw.as_deref())).bindings, bindings_of(&step["bindings"]), "{name}");
    }
    assert_eq!(serde_json::from_str::<Value>(raw.as_deref().expect("a stored log")).expect("JSON"), corpus["commits"]["log"], "the stored log is React's `{{version, events}}` value");
    for log in corpus["logs"].as_array().expect("logs") {
        assert_eq!(replay_local_folder_events(&local_folder_events_of_log(log["raw"].as_str())).bindings, bindings_of(&log["bindings"]), "{}", log["name"]);
    }
    for offer in corpus["offers"].as_array().expect("offers") {
        let bindings = LocalFolderBindings { bindings: bindings_of(&offer["bindings"]) };
        let identity = offer["identity"].as_object().map(|identity| LocalFolderIdentity {
            document_id: identity["documentId"].as_str().expect("documentId").into(),
            plugin_id: identity["pluginId"].as_str().expect("pluginId").into(),
            app_id: identity["appId"].as_str().expect("appId").into(),
        });
        let expected = (!offer["offer"].is_null()).then(|| binding_of(&offer["offer"]));
        assert_eq!(local_folder_reconnect_offer(&bindings, identity.as_ref(), offer["attached"].as_str().as_slice()), expected, "{}", offer["name"]);
    }
    for pair in corpus["names"].as_array().expect("names") {
        assert_eq!(local_folder_name(pair[0].as_str().expect("path")), pair[1].as_str().expect("name"));
    }
    let folder = corpus["texts"]["folder"].as_str().expect("folder");
    for (locale, tongue) in [(Locale::En, "en"), (Locale::De, "de")] {
        for (text, key) in [(LocalFolderText::Label, "label"), (LocalFolderText::Message, "message"), (LocalFolderText::Attach, "attach"), (LocalFolderText::Forget, "forget")] {
            assert_eq!(local_folder_text(text, folder, locale), corpus["texts"][tongue][key].as_str().expect("text"), "{tongue}.{key}");
        }
    }
}

/// ⚖️ LAW (React's `reconnect-offer.test.ts`, shared corpus `🔁️fresh-identity`): a program minting a fresh document identity
/// on every boot is offered its newest remembered folder, an exact identity wins, an attached document is never offered,
/// and a reconnect addresses the remembered document.
#[test]
fn the_fresh_identity_corpus_holds_on_wgpu() {
    let corpus: Value = serde_json::from_str(include_str!("../../../🏛️ShellHost/📎️local-folders/🧪️tests/🔁️fresh-identity/🔣️.json")).expect("the fresh-identity corpus parses");
    let bindings = LocalFolderBindings { bindings: bindings_of(&corpus["bindings"]) };
    let identity_of = |program: &Value, document_id: &str| LocalFolderIdentity { document_id: document_id.into(), plugin_id: program["pluginId"].as_str().expect("pluginId").into(), app_id: program["appId"].as_str().expect("appId").into() };
    for row in corpus["offers"].as_array().expect("offers") {
        let program = if row["program"].is_null() { &corpus["program"] } else { &row["program"] };
        let attached: Vec<&str> = row["attached"].as_array().expect("attached").iter().map(|id| id.as_str().expect("id")).collect();
        let offer = local_folder_reconnect_offer(&bindings, Some(&identity_of(program, row["identity"].as_str().expect("identity"))), &attached);
        assert_eq!(offer.as_ref().map(|binding| binding.document_id.as_str()), row["offer"].as_str(), "{}", row["name"]);
    }
    assert_eq!(local_folder_reconnect_offer(&bindings, None, &[]), None, "no identity is offered nothing");
    for row in corpus["attachTargets"].as_array().expect("attachTargets") {
        assert_eq!(sync_attach_document_id(row["target"]["documentId"].as_str(), row["identity"].as_str()).as_deref(), row["documentId"].as_str(), "{}", row["name"]);
    }
}

/// ⚖️ LAW: the payload fixtures W2-B committed for `📎️attach-local-folder` and `✂️detach-local-folder` read as exactly the
/// mutation the config crate decodes them to.
#[test]
fn the_config_payload_fixtures_read_as_their_mutations() {
    for fixture in [
        include_str!("../../../../../../../🎚️config/🧪️tests/🧫️fixtures/🧬️mutations/📎️attach-local-folder/📎️remembers-the-folder-beside-another-document/🦠️mutation/🔣️.json"),
        include_str!("../../../../../../../🎚️config/🧪️tests/🧫️fixtures/🧬️mutations/✂️detach-local-folder/✂️forgets-the-folder-and-keeps-its-sibling/🦠️mutation/🔣️.json"),
    ] {
        let value: Value = serde_json::from_str(fixture).expect("JSON");
        let decoded = semio_os_config::io::text::mutations::decode_local_folders_config_mutation_json(fixture).expect("the config crate decodes it");
        assert_eq!(local_folders_mutation_of_value(&value), Some(decoded));
    }
}
//#endregion 📚️Corpus

//#region 🖥️NativeLifecycle
/// ⚖️ LAW (native): a folder attach is remembered for the document's own identity; after a restart the native shell
/// takes that folder up once, without a gesture, and restoring the folder's archive brings the program's history rows
/// and head back; a failed reattach is offered on the band instead of retried. A detach forgets it, so the next restart
/// has no binding and offers nothing. A program holding no document is told so and nothing is remembered.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_remembered_folder_comes_back_after_a_restart_and_a_detach_forgets_it() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    TEST_LOCAL_FOLDERS_LOG.with(|slot| *slot.borrow_mut() = None);
    LOADED.with(|loaded| loaded.borrow_mut().clear());
    let folder = scratch_folder("lifecycle");
    let path = folder.display().to_string();

    let mut unidentified = booted_shell(None);
    unidentified.prefs.locale_id = "de".into();
    semio_framework_async::block_on(ActionsCtx::of(&mut unidentified).attach_sync_backbone(format!("folder://{path}"))).expect("an unidentified attach is told, not faulted");
    let notice = unidentified.chrome.transient_notice().expect("a notice");
    assert_eq!((notice.code.as_deref(), notice.message.as_str()), (Some(SYNC_DOCUMENT_UNIDENTIFIED_CODE), "Dieses Programm hat kein Dokument zum Verbinden"));
    assert!(unidentified.history.local_folder_bindings.clone().unwrap_or_default().bindings.is_empty(), "nothing is remembered for no document");

    let mut first = booted_shell(Some("doc-7"));
    let binding = session_binding(&first, "doc-7", &path);
    first.history.remember_local_folder(binding.clone());
    let archive = protocol::DocumentArchivePack { parent_pack: vec![1, 2, 3], parent_spr: vec![4, 5], members: Vec::new() };
    let bytes = protocol::encode_document_archive_bytes(&archive).expect("an archive");
    semio_framework_async::block_on(store_sync::sync::FolderEventLogStorage::new(folder.clone()).write_archive("doc-7", FOLDER_TEST_SCHEMA, &bytes)).expect("the edit persists in the folder");
    drop(first);

    let mut restarted = booted_shell(Some("doc-7"));
    assert!(SHELL_DOCUMENT_TRANSPORTS.folder, "the native shell serves folders");
    assert_eq!(restarted.docs.folder_reconnect_offer(&restarted.history, &restarted.sync), Some(binding.clone()), "the restart remembers the folder for the same document");
    assert_eq!(restarted.docs.direct_reattach_candidate(&restarted.history, &restarted.sync), Some(binding.clone()), "the native shell takes it up itself");
    assert_eq!(restarted.docs.folder_reconnect_band_offer(&restarted.history, &restarted.sync), None, "no gesture is asked for");
    restarted.history.local_folder_reattach_tried = Some("doc-7".into());
    assert_eq!(restarted.docs.direct_reattach_candidate(&restarted.history, &restarted.sync), None, "a reattach that ran is not retried");
    assert_eq!(restarted.docs.folder_reconnect_band_offer(&restarted.history, &restarted.sync), Some(binding.clone()), "a failed reattach is offered on the band");
    DETACHED_LOADED.lock().unwrap().clear();
    *FOLDER_FIXTURE.lock().unwrap() = Some(FolderFixture { instance: restarted.docs.session.as_ref().expect("session").instance_id, expected: bytes.clone(), key: None, offset: 0, phase: 0 });
    restarted.plugins.plugins.iter_mut().find(|program| program.plugin_id == binding.plugin_id).expect("the session's program").install_fixture_document(detached_restored_program());
    assert_eq!(semio_framework_async::block_on(WindowActionsCtx::of(&mut restarted).restore_folder_archive(&path, "doc-7")), Ok(true));
    assert_eq!(take_detached_folder(&mut restarted), Ok(true));
    assert_eq!(*DETACHED_LOADED.lock().unwrap(), vec![archive], "the folder's own archive reached the program");
    assert_eq!(FOLDER_FIXTURE.lock().unwrap().as_ref().unwrap().phase, 4, "the paged operation reached its matching terminal response");
    semio_framework_async::block_on(SessionCtx::of(&mut restarted).refresh_history_snapshot());
    assert_eq!(history_rows_oldest_first(&restarted.history.history_entries).into_iter().map(|entry| entry.key()).collect::<Vec<_>>(), ["edit:e-1", "edit:e-2"], "the rows are the archive's");
    assert_eq!(restarted.history.history_current_checkpoint_id.as_deref(), Some("cp-2"), "the head is the archive's");
    assert_eq!(semio_framework_async::block_on(WindowActionsCtx::of(&mut restarted).restore_folder_archive(&path, "doc-other")), Ok(true));
    assert_eq!(take_detached_folder(&mut restarted), Ok(false), "a folder holding no archive for the document restores nothing");

    restarted.history.forget_local_folder("doc-7");
    retire_shell_documents(&mut restarted);
    drop(restarted);
    let after_detach = booted_shell(Some("doc-7"));
    assert!(after_detach.history.local_folder_bindings.clone().unwrap_or_default().bindings.is_empty(), "a detach leaves no binding");
    assert_eq!((after_detach.docs.folder_reconnect_offer(&after_detach.history, &after_detach.sync), after_detach.docs.direct_reattach_candidate(&after_detach.history, &after_detach.sync)), (None, None));
    let _ = std::fs::remove_dir_all(folder);
}
//#endregion 🖥️NativeLifecycle

//#region 🌐️ReconnectBand
fn paint_folder_band(mut shell: &mut ShellState) -> Vec<HitTarget<ActionDescriptor>> {
    let mut cursor = ShellChromeChildCursor::default();
    let (mut overlay, mut atlas, mut input, theme) = (DrawList::default(), FontAtlas::builtin(), InputState::<ActionDescriptor>::default(), Theme::light());
    for _ in 0..100_000 {
        if OverlaysViewCtx::of(&mut shell).render_folder_reconnect_band_step(&mut cursor, &mut overlay, &mut atlas, &mut input, &theme) {
            return input.staged_hits().to_vec();
        }
    }
    panic!("the folder reconnect band step never completed");
}

/// ⚖️ LAW (React's `LocalFolderReconnectBand`): once its direct reattach ran and left the document unattached, the shell
/// offers the remembered folder as a polite status named by its message and described by what it is about, with
/// "Reconnect folder" and "Forget folder" buttons dispatching the shell's sync verbs for the document — in both locales;
/// before that reattach ran nothing is offered, and "Forget folder" forgets it and the band goes.
#[test]
fn a_failed_reattach_offers_an_accessible_reconnect_band_and_forget_retires_it() {
    TEST_LOCAL_FOLDERS_LOG.with(|slot| *slot.borrow_mut() = None);
    let corpus = corpus();
    let mut shell = booted_shell(Some("doc-7"));
    let binding = session_binding(&shell, "doc-7", "/Users/ada/Documents/drawings");
    shell.history.remember_local_folder(binding.clone());
    assert!(paint_folder_band(&mut shell).is_empty() && shell.docs.folder_reconnect_band_offer(&shell.history, &shell.sync).is_none(), "no band before the shell tried the folder itself");
    shell.history.local_folder_reattach_tried = Some("doc-7".into());
    assert_eq!(shell.docs.direct_reattach_candidate(&shell.history, &shell.sync), None, "a reattach that ran is not retried");
    for (locale, tongue) in [("en", "en"), ("de", "de")] {
        shell.prefs.locale_id = locale.into();
        let hits = paint_folder_band(&mut shell);
        let events: Vec<(String, String, String)> = hits.iter().filter_map(|hit| Some((hit.control_id.clone()?, hit.event.as_ref()?.action.clone(), hit.event.as_ref()?.args.as_ref()?.get("documentId")?.as_str()?.to_string()))).collect();
        assert_eq!(events, [(FOLDER_RECONNECT_CONTROL_ID.to_string(), FOLDER_RECONNECT_ACTION.to_string(), "doc-7".to_string()), (FOLDER_FORGET_CONTROL_ID.to_string(), FOLDER_FORGET_ACTION.to_string(), "doc-7".to_string())]);
        assert!(hits.iter().all(|hit| hit.event.as_ref().is_some_and(|event| event.controller_id == "framework.sync")));
        let nodes = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(&hits);
        let status = nodes.iter().find(|node| node.key == FOLDER_RECONNECT_STATUS_ID).expect("the band's status node");
        assert_eq!((status.role.as_str(), status.live.as_str(), status.label.as_deref(), status.description.as_deref()), ("status", "polite", corpus["texts"][tongue]["message"].as_str(), corpus["texts"][tongue]["label"].as_str()), "{tongue}");
        for (control_id, key) in [(FOLDER_RECONNECT_CONTROL_ID, "attach"), (FOLDER_FORGET_CONTROL_ID, "forget")] {
            let button = nodes.iter().find(|node| node.key == control_id).unwrap_or_else(|| panic!("{control_id} is projected"));
            assert_eq!((button.role.as_str(), button.label.as_deref()), ("button", corpus["texts"][tongue][key].as_str()), "{tongue}: {control_id}");
        }
    }
    let forget = ActionDescriptor { controller_id: "framework.sync".into(), action: FOLDER_FORGET_ACTION.into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "documentId": "doc-7" }) };
    semio_framework_async::block_on(ActionsCtx::of(&mut shell).handle_sync_action(forget)).expect("forget routes");
    assert!(shell.history.local_folder_bindings.clone().unwrap_or_default().bindings.is_empty());
    assert!(paint_folder_band(&mut shell).is_empty(), "the band is gone");
    assert!(PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(&[]).iter().all(|node| node.key != FOLDER_RECONNECT_STATUS_ID));
}

/// ⚖️ LAW (React's `max-w-[90vw] flex-wrap` band): on a desktop the reconnect band is one row with its two buttons
/// right-aligned after the message; on a phone-width viewport it stays within 90 % of the viewport, wraps the message at
/// its words without losing one, and flows both buttons below it inside the band; above a time-travel band it stacks
/// just over it.
#[test]
fn the_reconnect_band_is_one_row_on_a_desktop_and_wraps_compact_on_a_phone() {
    let theme = Theme::light();
    let corpus = corpus();
    let texts = &corpus["texts"]["de"];
    let (message, reconnect, forget) = (texts["message"].as_str().expect("message").to_string(), texts["attach"].as_str().expect("attach").to_string(), texts["forget"].as_str().expect("forget").to_string());
    let wide = folder_reconnect_band_plan(message.clone(), reconnect.clone(), forget.clone(), None, 1280.0, 720.0, &theme);
    assert_eq!(wide.lines.len(), 1, "one row on a desktop");
    assert!(wide.lines[0].rect.x + wide.lines[0].rect.w <= wide.buttons[0].3.x && wide.buttons[0].3.x + wide.buttons[0].3.w <= wide.buttons[1].3.x, "message, Reconnect, Forget in reading order");
    for width in [375.0_f32, 320.0] {
        let phone = folder_reconnect_band_plan(message.clone(), reconnect.clone(), forget.clone(), None, width, 812.0, &theme);
        let band = phone.band;
        assert!(band.x >= 0.0 && band.w <= width * 0.9 + 0.001, "{width}: within 90 % of the viewport");
        assert!(phone.lines.len() > 1, "{width}: the message wraps: {:?}", phone.lines);
        assert_eq!(phone.lines.iter().map(|line| line.text.as_str()).collect::<Vec<_>>().join(" "), message, "{width}: every word, in order");
        let last = phone.lines.last().expect("a line").rect;
        for (_, _, _, rect) in &phone.buttons {
            assert!(rect.x >= band.x && rect.x + rect.w <= band.x + band.w + 0.001 && rect.y >= last.y + last.h - 0.001 && rect.y + rect.h <= band.y + band.h + 0.001, "{width}: a button below the message, inside the band");
        }
        let below = Rect::new(0.0, 700.0, width, 60.0);
        let stacked = folder_reconnect_band_plan(message.clone(), reconnect.clone(), forget.clone(), Some(below), width, 812.0, &theme);
        assert!(stacked.band.y + stacked.band.h <= below.y + 0.001, "{width}: stacked flush over the time-travel band");
    }
}
//#endregion 🌐️ReconnectBand

//#region 🗃️HostRouteFolder
fn door_corpus() -> Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️wgpu-backbone-folder-door/🔣️.json")).expect("the shared folder door corpus parses")
}

/// ⚖️ LAW (shared with the page's `backboneFolderHop`): every request of the corpus is exactly the JSON the shell sends,
/// and every answer the page gives reads as the corpus says — the stored archive's bytes, nothing written yet, a write
/// acknowledged, or the refusal by status or transport error.
#[test]
fn the_shared_backbone_folder_door_corpus_holds_on_wgpu() {
    let corpus = door_corpus();
    for request in corpus["requests"].as_array().expect("requests") {
        let verb = if request["verb"] == "write" { BackboneFolderVerb::Write } else { BackboneFolderVerb::Read };
        let json: Value = serde_json::from_str(&backbone_folder_request(verb, request["uri"].as_str().expect("uri"), request["documentId"].as_str().expect("documentId"), request["schema"].as_str())).expect("JSON");
        assert_eq!(json, request["json"], "{}", request["name"]);
    }
    for answer in corpus["answers"].as_array().expect("answers") {
        let page = answer["page"].to_string();
        let shell = if answer["verb"] == "write" {
            backbone_folder_write_answer(&page).map(|()| serde_json::json!({ "written": true }))
        } else {
            backbone_folder_read_answer(&page).map(|bytes| serde_json::json!({ "bytes": bytes.map(semio_framework_io_base64::base64_standard_encode) }))
        };
        assert_eq!(shell.unwrap_or_else(|error| serde_json::json!({ "error": error })), answer["shell"], "{}", answer["name"]);
    }
}

fn door_requests() -> Vec<(String, Option<String>)> {
    TEST_BACKBONE_FOLDER_HOST.with(|host| host.borrow().1.iter().map(|request| (request["verb"].as_str().unwrap_or_default().to_string(), request["schema"].as_str().map(str::to_string))).collect())
}

/// ⚖️ LAW (browser build, React's worker folder transport): a folder attach through the host route with nothing stored
/// writes the document's archive there under its schema and remembers the folder; while bound the document is not
/// offered again, every history change writes the archive once — never while a history edit is open — and a detach
/// writes the last change and forgets the folder. After a restart the browser offers the band (it waits for the
/// person's gesture), and reconnecting restores the folder's archive with its rows and head.
#[test]
fn a_browser_folder_keeps_its_archive_through_the_host_route_and_comes_back_after_a_restart() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    TEST_LOCAL_FOLDERS_LOG.with(|slot| *slot.borrow_mut() = None);
    TEST_BACKBONE_FOLDER_HOST.with(|host| *host.borrow_mut() = Default::default());
    LOADED.with(|loaded| loaded.borrow_mut().clear());
    let uri = "folder:///Users/ada/drawings".to_string();
    let mut shell = booted_shell(Some("doc-7"));
    shell.history.local_folder_direct_reattach = false;
    let binding = session_binding(&shell, "doc-7", "/Users/ada/drawings");
    let program = binding.plugin_id.clone();
    shell.plugins.plugins.iter_mut().find(|entry| entry.plugin_id == program).expect("the session's program").install_fixture_document(restored_program());
    let identity = shell.docs.sync_program_identity().expect("the session's document identity");
    semio_framework_async::block_on(WindowActionsCtx::of(&mut shell).attach_host_route_backbone(uri.clone(), identity.clone())).expect("the host route attach");
    let schema = shell.docs.session.as_ref().expect("session").app.io.artifact_schema.clone();
    assert_eq!(door_requests(), [("read".to_string(), None), ("write".to_string(), Some(schema.clone()))], "nothing stored: read, then the document's own archive written under its schema");
    let stored = TEST_BACKBONE_FOLDER_HOST.with(|host| host.borrow().0.get(&(uri.clone(), "doc-7".to_string())).cloned()).expect("the host holds the archive");
    assert_eq!(semio_framework_async::block_on(protocol::decode_document_archive_bytes(&stored)).expect("an archive"), program_archive());
    assert_eq!((shell.sync.sync_backbone_uri.as_deref(), shell.history.local_folder_bindings.clone().unwrap_or_default().bindings), (Some(uri.as_str()), vec![binding.clone()]), "bound, shown on the sync card and remembered");
    assert_eq!((shell.docs.folder_reconnect_offer(&shell.history, &shell.sync), shell.docs.folder_reconnect_band_offer(&shell.history, &shell.sync)), (None, None), "a bound document is not offered");

    assert!(!semio_framework_async::block_on(SessionCtx::of(&mut shell).flush_host_route_folder()), "an unchanged history writes nothing");
    shell.history.history_cursor += 1;
    assert!(semio_framework_async::block_on(SessionCtx::of(&mut shell).flush_host_route_folder()), "a history change writes the archive");
    assert!(!semio_framework_async::block_on(SessionCtx::of(&mut shell).flush_host_route_folder()), "once");
    shell.history.history_cursor += 1;
    SessionCtx::of(&mut shell).observe_history_time_travel(Some(&semio_framework::kernel::HistoryTimeTravel { session_id: "1".into(), generation: 1, stage: semio_framework::kernel::HistoryTimeTravelStage::Editing, ..Default::default() }));
    assert!(!semio_framework_async::block_on(SessionCtx::of(&mut shell).flush_host_route_folder()), "never while a history edit is open");
    SessionCtx::of(&mut shell).observe_history_time_travel(None);
    assert!(semio_framework_async::block_on(SessionCtx::of(&mut shell).detach_host_route_folder()), "the detach writes the last change");
    assert_eq!(door_requests().iter().filter(|(verb, _)| verb == "write").count(), 3);
    assert!(shell.sync.sync_backbone_uri.is_none() && shell.history.local_folder_bindings.clone().unwrap_or_default().bindings.is_empty(), "unbound and forgotten");

    shell.history.remember_local_folder(binding.clone());
    retire_shell_documents(&mut shell);
    drop(shell);
    let mut restarted = booted_shell(Some("doc-7"));
    restarted.history.local_folder_direct_reattach = false;
    restarted.plugins.plugins.iter_mut().find(|entry| entry.plugin_id == program).expect("the session's program").install_fixture_document(restored_program());
    assert_eq!((restarted.docs.direct_reattach_candidate(&restarted.history, &restarted.sync), restarted.docs.folder_reconnect_band_offer(&restarted.history, &restarted.sync)), (None, Some(binding.clone())), "the browser never reopens a folder by itself; it offers the band");
    semio_framework_async::block_on(WindowActionsCtx::of(&mut restarted).attach_host_route_backbone(uri.clone(), identity)).expect("the reconnect");
    assert_eq!(LOADED.with(|loaded| loaded.borrow().clone()), vec![program_archive()], "the folder's archive reached the program");
    assert_eq!(history_rows_oldest_first(&restarted.history.history_entries).into_iter().map(|entry| entry.key()).collect::<Vec<_>>(), ["edit:e-1", "edit:e-2"], "the rows are the archive's");
    assert_eq!(restarted.history.history_current_checkpoint_id.as_deref(), Some("cp-2"), "the head is the archive's");
    assert_eq!(restarted.docs.folder_reconnect_band_offer(&restarted.history, &restarted.sync), None, "reconnected, the band is gone");
    retire_shell_documents(&mut restarted);
}

/// ⚖️ LAW (`📓️api-stepped-document-load.md` §4): a whole-document load of a `(pack, spr)` pair — a hub checkpoint seed, a
/// `LoadDocument` effect, a rebootstrap reseed — reaches the program as the stepped archive load of an archive without
/// members, the one load path; nothing loads a pack in one shot.
#[test]
fn a_plain_document_load_is_the_stepped_archive_load_without_members() {
    LOADED.with(|loaded| loaded.borrow_mut().clear());
    let mut shell = booted_shell(Some("doc-3"));
    let program = shell.docs.session.as_ref().expect("session").plugin_id.clone();
    let entry = shell.plugins.plugins.iter_mut().find(|entry| entry.plugin_id == program).expect("the session's program");
    entry.install_fixture_document(restored_program());
    semio_framework_async::block_on(entry.load_app_document_pack(1, &[1, 2], &[3])).expect("the load");
    assert_eq!(LOADED.with(|loaded| loaded.borrow().clone()), vec![protocol::DocumentArchivePack { parent_pack: vec![1, 2], parent_spr: vec![3], members: Vec::new() }]);
}

#[test]
fn an_operation_document_load_retains_its_origin_until_the_archive_load() {
    let mut shell = booted_shell(Some("doc-3"));
    let origin = semio_framework::kernel::HostEffectOrigin { receiver: 1, operation: "9007199254740993".into(), generation: "3".into(), sequence: 2, attempt: 1 };
    let effect = semio_framework::kernel::Effect::LoadOperationDocument { pack: vec![1, 2], spr: vec![3], origin: origin.clone() };
    assert_eq!(shell.docs.host_effect_earned_scope(std::slice::from_ref(&effect)), semio_framework::kernel::UiDirtyScope::Full);
    WindowActionsCtx::of(&mut shell).queue_host_effects("fixture", vec![effect]);
    match shell.settle.deferred_document_load.as_ref() {
        Some(semio_renderer_wgpu_shell_surfaces::DeferredDocumentLoad::Queued { pack, spr, origin: Some(actual), .. }) => {
            assert_eq!(pack, &[1, 2]);
            assert_eq!(spr, &[3]);
            assert_eq!(actual, &origin);
        }
        _ => panic!("the operation load and its exact origin must be queued together"),
    }
    retire_shell_documents(&mut shell);
}

#[test]
fn space_route_keeps_attributed_load_owner_and_rejects_foreign_receivers() {
    let mut shell = booted_shell(Some("doc-3"));
    LOADED.with(|loaded| loaded.borrow_mut().clear());
    let session = shell.docs.session.as_ref().unwrap().clone();
    let origin = semio_framework::kernel::HostEffectOrigin { receiver: session.instance_id, operation: "9".into(), generation: "3".into(), sequence: 2, attempt: 1 };
    let effect = semio_framework::kernel::Effect::LoadOperationDocument { pack: vec![1, 2], spr: vec![3], origin: origin.clone() };
    ActionsCtx::of(&mut shell).queue_space_route_loads(&session, vec![effect]).expect("owner admits load");
    match shell.settle.deferred_document_load.as_ref() {
        Some(semio_renderer_wgpu_shell_surfaces::DeferredDocumentLoad::Queued { origin: Some(actual), following, .. }) => {
            assert_eq!(actual, &origin);
            assert_eq!(following.session.as_ref(), Some(&(session.plugin_id.clone(), session.instance_id)));
        }
        _ => panic!("the route must preserve the load origin"),
    }
    let key = semio_renderer_wgpu_shell_surfaces::DocumentLoadOperation { plugin: session.plugin_id.clone(), instance: session.instance_id, operation: 9, generation: 3 };
    shell.settle.document_load_operations.bind(Some((session.plugin_id.clone(), session.instance_id)));
    shell.settle.document_load_operations.reserve(key).unwrap().store(true, Ordering::Release);
    assert!(WindowActionsCtx::of(&mut shell).poll_deferred_document_effects());
    assert!(shell.settle.deferred_document_load.is_none());
    assert!(LOADED.with(|loaded| loaded.borrow().is_empty()));
    let foreign = semio_framework::kernel::HostEffectOrigin { receiver: session.instance_id.wrapping_add(1), ..origin };
    let effect = semio_framework::kernel::Effect::LoadOperationDocument { pack: vec![1], spr: vec![2], origin: foreign };
    assert!(ActionsCtx::of(&mut shell).queue_space_route_loads(&session, vec![effect]).is_err());
    assert!(shell.settle.deferred_document_load.is_none());
    let mut stale = session.clone();
    stale.instance_id = session.instance_id.wrapping_add(1);
    let effect = semio_framework::kernel::Effect::LoadDocument { pack: vec![1], spr: vec![2] };
    assert!(ActionsCtx::of(&mut shell).queue_space_route_loads(&stale, vec![effect]).is_err());
    assert!(shell.settle.deferred_document_load.is_none());
    retire_shell_documents(&mut shell);
}

#[test]
fn an_operation_document_load_with_a_foreign_receiver_never_starts() {
    let mut shell = booted_shell(Some("doc-3"));
    LOADED.with(|loaded| loaded.borrow_mut().clear());
    let instance_id = shell.docs.session.as_ref().expect("session").instance_id;
    let origin = semio_framework::kernel::HostEffectOrigin { receiver: instance_id.wrapping_add(1), operation: "1".into(), generation: "3".into(), sequence: 2, attempt: 1 };
    let effect = semio_framework::kernel::Effect::LoadOperationDocument { pack: vec![1, 2], spr: vec![3], origin };
    WindowActionsCtx::of(&mut shell).queue_host_effects("fixture", vec![effect]);
    assert!(shell.settle.deferred_document_load.is_some());
    assert!(WindowActionsCtx::of(&mut shell).poll_deferred_document_effects());
    assert!(shell.settle.deferred_document_load.is_none());
    assert!(LOADED.with(|loaded| loaded.borrow().is_empty()));
    retire_shell_documents(&mut shell);
}

#[test]
fn an_exact_cancelled_queued_operation_does_not_load() {
    let mut shell = booted_shell(Some("doc-3"));
    LOADED.with(|loaded| loaded.borrow_mut().clear());
    let session = shell.docs.session.as_ref().expect("session").clone();
    let key = semio_renderer_wgpu_shell_surfaces::DocumentLoadOperation { plugin: session.plugin_id.clone(), instance: session.instance_id, operation: 9, generation: 3 };
    shell.settle.document_load_operations.bind(Some((session.plugin_id, session.instance_id)));
    shell.settle.document_load_operations.reserve(key).expect("cancel slot").store(true, Ordering::Release);
    let origin = semio_framework::kernel::HostEffectOrigin { receiver: session.instance_id, operation: "9".into(), generation: "3".into(), sequence: 2, attempt: 1 };
    WindowActionsCtx::of(&mut shell).queue_host_effects("fixture", vec![semio_framework::kernel::Effect::LoadOperationDocument { pack: vec![1], spr: vec![2], origin }]);
    assert!(WindowActionsCtx::of(&mut shell).poll_deferred_document_effects());
    assert!(shell.settle.deferred_document_load.is_none());
    assert!(LOADED.with(|loaded| loaded.borrow().is_empty()));
    assert!(shell.settle.document_load_operations.active.is_empty());
    retire_shell_documents(&mut shell);
}

#[test]
fn cancel_discards_only_its_response_carried_load() {
    use semio_renderer_wgpu_shell_surfaces::{DocumentLoadOperation, DocumentLoadOperations};
    let fixture: Value = serde_json::from_str(include_str!("🧫️handoff.json")).unwrap();
    let owner = &fixture["owner"];
    let key = DocumentLoadOperation { plugin: owner["plugin"].as_str().unwrap().into(), instance: owner["instance"].as_u64().unwrap() as u32, operation: owner["operation"].as_u64().unwrap(), generation: owner["generation"].as_u64().unwrap() };
    let mut operations = DocumentLoadOperations::default();
    operations.bind(Some((key.plugin.clone(), key.instance)));
    for row in fixture["effects"].as_array().unwrap() {
        let origin = semio_framework::kernel::HostEffectOrigin { receiver: row["receiver"].as_u64().unwrap() as u32, operation: row["operation"].as_str().unwrap().into(), generation: row["generation"].as_str().unwrap().into(), sequence: 1, attempt: 1 };
        let mut effects = vec![semio_framework::kernel::Effect::LoadOperationDocument { pack: vec![1], spr: vec![2], origin }];
        operations.discard_cancelled_handoff(&key, &mut effects);
        assert_eq!(effects.is_empty(), row["cancelled"].as_bool().unwrap(), "{row}");
    }
    assert!(operations.active.is_empty());
    operations.bind(Some(("other".into(), key.instance)));
    let origin = semio_framework::kernel::HostEffectOrigin { receiver: key.instance, operation: "9".into(), generation: "3".into(), sequence: 1, attempt: 1 };
    let mut effects = vec![semio_framework::kernel::Effect::LoadOperationDocument { pack: vec![1], spr: vec![2], origin }];
    operations.discard_cancelled_handoff(&key, &mut effects);
    assert_eq!(effects.len(), 1);
}

#[test]
fn operation_load_receipts_are_exact_and_retire_with_the_owner() {
    use semio_renderer_wgpu_shell_surfaces::{DocumentLoadOperation, DocumentLoadOperations};
    let mut operations = DocumentLoadOperations::default();
    operations.bind(Some(("fixture".into(), 7)));
    let a = DocumentLoadOperation { plugin: "fixture".into(), instance: 7, operation: 9, generation: 3 };
    let b = DocumentLoadOperation { operation: 10, ..a.clone() };
    let cancel_a = operations.reserve(a.clone()).expect("first slot");
    let cancel_b = operations.reserve(b.clone()).expect("second slot");
    cancel_a.store(true, Ordering::Release);
    assert!(operations.finish(&a, true));
    assert!(!cancel_b.load(Ordering::Acquire));
    assert!(operations.committed.contains(&a));
    assert!(!operations.committed.contains(&b));
    operations.bind(Some(("fixture".into(), 8)));
    assert!(cancel_b.load(Ordering::Acquire));
    assert!(operations.active.is_empty() && operations.committed.is_empty());
    assert!(!operations.finish(&b, true));
    assert!(operations.committed.is_empty());
    assert!(operations.reserve(b).is_err());
}
//#endregion 🗃️HostRouteFolder

//#region 🗂️LocalFilesBand
fn kept_json(rows: &[(&str, u64, bool)]) -> String {
    let documents: Vec<Value> = rows.iter().map(|(id, admitted, surface)| {
        let mut row = serde_json::json!({ "documentId": id, "schema": "s.draw/v1", "name": format!("{id}.draw"), "storage": "folder", "target": format!("/data/{id}"), "admittedAtMs": admitted });
        if *surface { row["surface"] = serde_json::json!({ "pluginId": "draw", "appId": "draw@1/any#editor" }); }
        row
    }).collect();
    serde_json::json!({ "documents": documents }).to_string()
}

fn paint_local_files(shell: &mut ShellState) -> Vec<HitTarget<ActionDescriptor>> {
    let mut cursor = ShellChromeChildCursor::default();
    let (mut overlay, mut atlas, mut input, theme) = (DrawList::default(), FontAtlas::builtin(), InputState::<ActionDescriptor>::default(), Theme::light());
    for _ in 0..100_000 {
        if OverlaysViewCtx::of(shell).render_local_files_band_step(&mut cursor, &mut overlay, &mut atlas, &mut input, &theme) {
            return input.staged_hits().to_vec();
        }
    }
    panic!("the local files band step never completed");
}

fn listed_ids(hits: &[HitTarget<ActionDescriptor>]) -> Vec<String> {
    hits.iter().filter(|hit| hit.kind == semio_ui_wgpu_input::HitKind::Button).filter_map(|hit| {
        let event = hit.event.as_ref().filter(|event| event.action == semio_renderer_wgpu_shell_prefs::LOCAL_FILE_OPEN_ACTION)?;
        event.args.as_ref()?.get("documentId")?.as_str().map(str::to_string)
    }).collect()
}

/// ⚖️ LAW (React's `LocalFilesV1`): the page's facet snapshot and the native local catalog list the same documents in the same order: only those that name a surface, newest admitted first, the id breaking a tie; and a native admission or retirement moves the listing.
#[test]
fn both_stores_list_the_documents_react_lists_in_react_s_order() {
    let rows = [("b", 20, true), ("a", 20, true), ("old", 5, true), ("plain", 99, false), ("new", 30, true)];
    let from_page = semio_renderer_wgpu_shell_history::local_file_rows_of_json(&kept_json(&rows));
    assert_eq!(from_page.iter().map(|row| row.document_id.as_str()).collect::<Vec<_>>(), ["new", "a", "b", "old"]);
    let mut shell = booted_shell(None);
    for (id, admitted, surface) in rows.iter().filter(|row| row.2) {
        assert!(shell.history.record_local_document(id, "s.draw/v1", &format!("{id}.draw"), &format!("/data/{id}"), "draw", "draw@1/any#editor", *admitted), "{surface}");
    }
    assert_eq!(shell.history.local_files, from_page, "the native catalog lists what the page's facet lists");
    assert!(shell.history.unlist_local_document("new"));
    assert_eq!(shell.history.local_files.iter().map(|row| row.document_id.as_str()).collect::<Vec<_>>(), ["a", "b", "old"]);
}

/// ⚖️ Host mode projects each kept document in catalog order, with address actions on desktop and a bounded scroll window.
#[test]
fn the_listing_is_host_mode_only_lists_every_document_and_scrolls_when_it_overflows() {
    let mut shell = booted_shell(None);
    let ids: Vec<String> = (0..8).map(|index| format!("d{index}")).collect();
    shell.history.set_local_files_from_json(&kept_json(&ids.iter().enumerate().map(|(index, id)| (id.as_str(), index as u64, true)).collect::<Vec<_>>()));
    shell.chrome.screen_w = 1280.0;
    shell.chrome.screen_h = 720.0;
    let host = shell.plugins.host_capability.take();
    assert!(paint_local_files(&mut shell).is_empty(), "no listing outside host mode");
    assert!(PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(&[]).iter().all(|node| node.key != semio_renderer_wgpu_shell_prefs::LOCAL_FILES_STATUS_ID));
    shell.plugins.host_capability = host;
    let hits = paint_local_files(&mut shell);
    assert_eq!(listed_ids(&hits), ["d7", "d6", "d5", "d4", "d3", "d2", "d1", "d0"], "every document, newest first");
    assert!(hits.iter().filter(|hit| hit.kind == semio_ui_wgpu_input::HitKind::Button).all(|hit| hit.event.as_ref().is_some_and(|event| event.controller_id == "framework.sync")));
    #[cfg(not(target_arch = "wasm32"))]
    {
        let copied: Vec<_> = hits.iter().filter_map(|hit| {
            let event = hit.event.as_ref().filter(|event| event.action == semio_renderer_wgpu_shell_prefs::LOCAL_FILE_ADDRESS_ACTION)?;
            event.args.as_ref()?.get("documentId")?.as_str()
        }).collect();
        assert_eq!(copied, ["d7", "d6", "d5", "d4", "d3", "d2", "d1", "d0"]);
    }
    for (locale, title) in [("en", "Files on this device"), ("de", "Dateien auf diesem Gerät")] {
        shell.prefs.locale_id = locale.into();
        let nodes = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(&[]);
        let section = nodes.iter().find(|node| node.key == semio_renderer_wgpu_shell_prefs::LOCAL_FILES_STATUS_ID).expect("the section's node");
        assert_eq!(section.label.as_deref(), Some(title), "{locale}");
    }
    let many: Vec<String> = (0..60).map(|index| format!("m{index:02}")).collect();
    shell.history.set_local_files_from_json(&kept_json(&many.iter().enumerate().map(|(index, id)| (id.as_str(), index as u64, true)).collect::<Vec<_>>()));
    shell.chrome.screen_h = 320.0;
    let first = listed_ids(&paint_local_files(&mut shell));
    assert!(!first.is_empty() && first.len() < many.len() && first[0] == "m59", "a window of the newest rows: {first:?}");
    shell.input.scroll_offsets.insert(semio_renderer_wgpu_shell_prefs::LOCAL_FILES_SCROLL_ID.into(), 1.0e6);
    let last = listed_ids(&paint_local_files(&mut shell));
    assert_eq!(last.last().map(String::as_str), Some("m00"), "the wheel reaches the oldest row and no further: {last:?}");
    assert_eq!(last.len(), first.len(), "the window keeps its size at the end");
}

/// ⚖️ LAW (React shows "Opening {name}…" with Cancel while the reopen runs): a kept reopen is the shell's cancellable open, its band reads React's status in both locales, and Cancel stops it through the open's token.
#[test]
fn a_kept_reopen_is_a_cancellable_open_that_reads_opening_name() {
    let mut opening = ShellDocumentOpening::new("a.draw".into(), ShellDocumentOpenPhase::Instantiating, "draw".into(), "draw@1/any#editor".into(), None, None);
    opening.kept = true;
    opening.cancel = Some(CancelToken::root_now());
    assert_eq!(document_opening_banner_text(&opening, chrome_now_ms(), false), "Opening a.draw…");
    assert_eq!(document_opening_banner_text(&opening, chrome_now_ms(), true), "a.draw wird geöffnet…");
    let token = opening.cancel.clone().expect("token");
    let mut shell = booted_shell(None);
    shell.opening.document_opening = Some(opening);
    shell.opening.cancel_document_opening();
    assert!(shell.opening.document_opening.as_ref().is_some_and(|opening| opening.cancel_requested) && token.is_cancelled_now());
}
//#endregion 🗂️LocalFilesBand

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_drop_queue_waits_and_rebinds_only_the_published_owner() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut shell = booted_shell(Some("current"));
    let queue = &mut shell.opening;
    let first = std::path::PathBuf::from("first.semio-archive");
    let second = std::path::PathBuf::from("second.semio-archive");
    let other = std::path::PathBuf::from("other.semio-archive");
    queue.dropped_sources.push_back((first.clone(), ("plugin".into(), 1), "controller".into()));
    queue.dropped_sources.push_back((second.clone(), ("plugin".into(), 1), "controller".into()));
    queue.dropped_sources.push_back((other.clone(), ("other".into(), 1), "controller".into()));
    assert!(queue.take_native_drop(true).is_none());
    assert_eq!(queue.take_native_drop(false).unwrap().0, first);
    assert!(queue.take_native_drop(true).is_none());
    queue.rebind_native_drops(("plugin", 1), ("plugin", 2));
    let (path, owner, _) = queue.take_native_drop(false).unwrap();
    assert_eq!((path, owner), (second, ("plugin".into(), 2)));
    let (path, owner, _) = queue.take_native_drop(false).unwrap();
    assert_eq!((path, owner), (other, ("other".into(), 1)));
    assert!(queue.take_native_drop(false).is_none());
}
