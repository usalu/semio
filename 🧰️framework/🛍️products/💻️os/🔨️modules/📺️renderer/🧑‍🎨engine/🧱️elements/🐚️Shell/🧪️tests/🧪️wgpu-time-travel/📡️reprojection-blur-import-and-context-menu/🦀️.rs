use semio_renderer_wgpu_shell_keys::PointerDeferred as _;
/// 📡️ Reprojection, blur, import and context menu: reprojection announcements, host window blur, cancellable import tasks and disabled context menu reasons.

//#region 📡️HistoryReprojectionStatus
/// 🖌️ Walks the reprojection band's retained step to completion; answers the opportunities it took and the hits it staged.
fn paint_reprojection_band(mut shell: &mut ShellState) -> (usize, Vec<HitTarget<ActionDescriptor>>) {
    let mut cursor = ShellChromeChildCursor::default();
    let (mut overlay, mut atlas, mut input, theme) = (DrawList::default(), FontAtlas::builtin(), InputState::<ActionDescriptor>::default(), Theme::light());
    for step in 0..100_000 {
        if OverlaysViewCtx::of(&mut shell).render_history_reprojection_band_step(&mut cursor, &mut overlay, &mut atlas, &mut input, &theme) {
            return (step, input.staged_hits().to_vec());
        }
    }
    panic!("the reprojection band step never completed");
}

/// ⚖️ LAW (audit W1E-3 on wgpu, the kernel's one status copy `🎠️kernel/🧫️fixtures/🧫️history-reprojection`, React's
/// `[data-semio-history-reprojection]`): every fixture case is announced OUTSIDE the History panel by the chrome node
/// `shell.history.reprojection`, named `<title>: <text>` in English and German — a progress bar over done/total while it replays,
/// a polite status while paused or refused, never announcing a refusal's raw code — and painted as one bottom band whose lines
/// read that message with its replay track; with no session open it offers Cancel replay while it replays and Replay again while
/// a remote change is paused (no generation), nothing for a refusal; stacked above an open session's band, which then owns the
/// controls; without a reprojection nothing is announced or painted.
#[test]
fn every_history_reprojection_is_announced_outside_the_history_panel() {
    let fixture: Value = serde_json::from_str(semio_renderer_wgpu_test_support::repo_text("🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️history-reprojection/🔣️.json")).expect("the shared history-reprojection fixture parses");
    let theme = Theme::light();
    let mut shell = session_shell();
    assert!(OverlaysViewCtx::of(&mut shell).history_reprojection_accessibility_node(1).is_none() && paint_reprojection_band(&mut shell).0 == 0, "nothing replays, nothing is announced or painted");
    let cases = fixture["cases"].as_array().expect("cases");
    assert!(!cases.is_empty());
    for case in cases {
        let name = case["name"].as_str().expect("name");
        let reprojection: HistoryReprojection = serde_json::from_value(case["reprojection"].clone()).unwrap_or_else(|error| panic!("{name}: a kernel HistoryReprojection: {error}"));
        let paused = case["paused"].as_bool().expect("paused");
        let running = !paused && reprojection.total > 0;
        shell.history.observe_history_reprojection(Some(&reprojection));
        for locale in ["en", "de"] {
            shell.prefs.locale_id = locale.into();
            let message = format!("{}: {}", case["title"][locale].as_str().expect("title"), case["text"][locale].as_str().expect("text"));
            let (steps, hits) = paint_reprojection_band(&mut shell);
            let nodes = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(&hits);
            let node = nodes.iter().find(|node| node.key == HISTORY_REPROJECTION_STATUS_ID).unwrap_or_else(|| panic!("{name} {locale}: announced"));
            assert_eq!(node.label.as_deref(), Some(message.as_str()), "{name} {locale}: named by the kernel's title and status line");
            assert_eq!(node.live, ui_contract::liveness_name(ui_contract::Liveness::Polite), "{name} {locale}: politely");
            assert!(node.description.is_none() && case["fault"].as_str().map_or(true, |code| !message.contains(code)), "{name} {locale}: a refusal's raw code is never announced: {node:?}");
            assert_eq!((node.role.as_str(), node.busy, node.value_now), ("status", running, None), "{name} {locale}: one stable status, busy while it replays");
            let progress = nodes.iter().find(|node| node.key == HISTORY_REPROJECTION_PROGRESS_ID);
            assert_eq!(progress.is_some(), running, "{name} {locale}: a progress bar only while it replays");
            if let Some(progress) = progress {
                assert_eq!((progress.role.as_str(), progress.value_min, progress.value_now, progress.value_max), ("progressbar", Some(0.0), Some(f64::from(reprojection.done)), Some(f64::from(reprojection.total))), "{name} {locale}");
                assert_eq!((progress.label.as_deref(), progress.value_text.as_deref()), (case["title"][locale].as_str(), case["text"][locale].as_str()), "{name} {locale}: named by the title, valued by the status line");
            }
            let (_, plan) = shell.prefs.history_reprojection_band_plan_for(&theme, &shell.chrome, &shell.history).expect("a band");
            assert_eq!((plan.lines.iter().map(|line| line.text.as_str()).collect::<Vec<_>>().join(" "), plan.progress.is_some()), (message.clone(), running), "{name} {locale}: its lines read the message, a track while it replays");
            assert!(steps > CHROME_BAND_FRAME_STEPS, "{name} {locale}: the band paints its frame and its lines");
            let expected = match (paused, running) {
                (true, _) => Some(("shell.history.reprojection.rerun", semio_framework::history_edit::HISTORY_EDIT_RERUN_ACTION_ID)),
                (false, true) => Some(("shell.history.reprojection.cancel-replay", semio_framework::history_edit::HISTORY_EDIT_CANCEL_REPLAY_ACTION_ID)),
                (false, false) => None,
            };
            let controls: Vec<(String, String, Option<Value>)> = hits.iter().map(|hit| (hit.control_id.clone().unwrap_or_default(), hit.event.as_ref().map(|event| event.action.clone()).unwrap_or_default(), hit.event.as_ref().and_then(|event| event.args.as_ref()).map(dsl_value_as_json))).collect();
            assert_eq!(controls, expected.map(|(control, action)| (control.to_string(), action.to_string(), None)).into_iter().collect::<Vec<_>>(), "{name} {locale}: the control a person can use, addressing no session");
            if let Some((control, _)) = expected {
                let button = nodes.iter().find(|node| node.key == control).unwrap_or_else(|| panic!("{name} {locale}: {control} is announced"));
                assert!(button.role == "button" && button.actionable && !button.disabled, "{name} {locale}: an enabled button: {button:?}");
            }
        }
    }
    shell.prefs.locale_id = "en".into();
    shell.history.observe_history_reprojection(Some(&HistoryReprojection { done: 3, total: 12, processed: None, kind: semio_framework::kernel::HistoryReprojectionKind::Step, paused: false, fault: None }));
    let editing = session("editing a mutation");
    SessionCtx::of(&mut shell).observe_history_time_travel(Some(&editing));
    let session_band = shell.prefs.time_travel_band_plan_for(&editing, &theme, &shell.chrome).band;
    let (_, plan) = shell.prefs.history_reprojection_band_plan_for(&theme, &shell.chrome, &shell.history).expect("still announced");
    assert!(plan.band.y + plan.band.h <= session_band.y && plan.control.is_none(), "stacked above the session band, which owns the controls: {plan:?} over {session_band:?}");
    assert!(paint_reprojection_band(&mut shell).1.is_empty(), "no control while a session is open");
    assert!(PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(&[]).iter().any(|node| node.key == HISTORY_REPROJECTION_STATUS_ID) && PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(&[]).iter().any(|node| node.key == TIME_TRAVEL_BAND_STATUS_ID), "both live nodes while a session is open");
    shell.history.observe_history_reprojection(None);
    assert!(OverlaysViewCtx::of(&mut shell).history_reprojection_accessibility_node(1).is_none() && paint_reprojection_band(&mut shell).0 == 0, "adopted: nothing announced or painted any more");
}
//#endregion 📡️HistoryReprojectionStatus

//#region 🫥️HostWindowBlur
/// ⚖️ LAW (React's pane `onBlur` when the page loses focus; S3-SPATIAL N9): a host window blur — native `Focused(false)`, the
/// browser's `host-window-blur` door — arms exactly one `hostEvent{windowId: <active pane>, kind: blur}` on the session's
/// controller at the shell's next drain, keeps the settle pump owed until then, and nothing more after it.
#[test]
fn a_host_window_blur_blurs_the_active_pane_for_its_program_once() {
    let mut shell = session_shell();
    assert!(!WindowActionsCtx::of(&mut shell).arm_host_window_blur(), "no blur, nothing armed");
    let previous = semio_renderer_wgpu_shell_window_actions::host_window_blur_generation();
    note_host_window_blur();
    let generation = semio_renderer_wgpu_shell_window_actions::host_window_blur_generation();
    assert_eq!(generation, previous.wrapping_add(1));
    assert!(PointerCtx::of(&mut shell).settle_pump_pending(), "a pending blur is work the settle pump owes");
    assert!(WindowActionsCtx::of(&mut shell).arm_host_window_blur(), "the drain takes the blur");
    assert_eq!(semio_renderer_wgpu_shell_window_actions::host_window_blur_generation(), generation);
    let controller_id = shell.docs.shell_command_controller_id(&shell.plugins).expect("the session's controller");
    let armed: Vec<(String, String, Value)> = shell.settle.deferred_actions.iter().filter(|action| action.action == semio_framework::HOST_EVENT_ACTION_ID).map(|action| (action.controller_id.clone(), action.action.clone(), args_of(action))).collect();
    assert_eq!(armed, [(controller_id, semio_framework::HOST_EVENT_ACTION_ID.to_string(), serde_json::json!({ "windowId": "main", "kind": semio_framework::HOST_EVENT_KIND_BLUR }))], "one blur for the active pane");
    assert!(!WindowActionsCtx::of(&mut shell).arm_host_window_blur(), "a blur is taken once");
}
//#endregion 🫥️HostWindowBlur

//#region 📥️ImportTransfer
/// 🧾️ A shell whose session app declares `importAbort`, holding one picked import of two files (`a.obj` of two chunks'
/// worth of payload, `b.obj` of one).
fn importing_shell() -> (ShellState, u64) {
    let mut shell = session_shell();
    shell.docs.session.as_mut().expect("session").app.actions.push(semio_framework::ActionDefinition::new(IMPORT_ABORT_ACTION_ID, LocalizedLabel::native("Abort import", "Import abbrechen"), semio_framework::ActionKind::Mutation, IconName::X));
    let chunk = semio_framework::kernel::import_payload_chunks("x").len();
    assert_eq!(chunk, 1, "a tiny file is one chunk");
    let opened = vec![OpenedFile { name: "a.obj".into(), contents: "a".repeat(400_000) }, OpenedFile { name: "b.obj".into(), contents: "b".into() }];
    let session = shell.docs.session.as_ref().expect("session");
    let owner = (session.plugin_id.clone(), session.instance_id);
    assert!(shell.opening.begin_import_transfer(PickedImport { owner, controller_id: "test.controller".into(), import_action: "importFile".into(), args: None, opened, multiple: true, refusal: None, #[cfg(not(target_arch = "wasm32"))] native_catalog: None }, None, &mut shell.chrome, Locale::En));
    let id = shell.opening.import_transfers.front().expect("the import").id;
    (shell, id)
}


#[test]
fn a_queued_paged_file_action_is_discarded_when_its_mounted_owner_changes() {
    use semio_renderer_wgpu_program_bridge::ProgramBridgeEntry;
    use semio_renderer_wgpu_shell_doc_open::{natural_action::NaturalActionRequest, natural_file_plan::NaturalFileAction};

    for replace_program in [false, true] {
        let mut shell = session_shell();
        let session = shell.docs.session.as_ref().unwrap();
        let owner = (session.plugin_id.clone(), session.instance_id);
        let controller = session.app.controller_id.clone();
        let manifest = semio_framework::PluginManifest {
            tags: vec![], child_slots: vec![], plugin_id: owner.0.clone(), label: LocalizedLabel::data("Test"),
            version: "1".into(), apps: vec![session.app.clone()], examples: vec![], capabilities: vec![],
            topic_contributions: vec![], commands: vec![], artifact_kinds: vec![], hosted_artifact_kinds: vec![],
            action_sets: vec![], dependencies: vec![], contributions: vec![],
        };
        let program = ProgramBridgeEntry::from_wasm(owner.0.clone(), None, None, std::path::PathBuf::from("missing-paged-picker-guest.wasm"), manifest.clone()).unwrap();
        assert!(program.native_generation_is_active());
        shell.plugins.plugins.push(program.clone());
        assert!(shell.opening.queue_natural_action(NaturalActionRequest {
            id: 0, owner: owner.clone(), controller, program,
            action: "importRoomStl".into(),
            spec: NaturalFileAction { accept: vec![".stl".into()], media_type: "model/stl".into(), maximum_bytes: 65_536, maximum_count: None },
            args: Some(DslValue::object([("expectedRevision".into(), DslValue::uint(73))])),
            multiple: false,
        }));
        if replace_program {
            shell.plugins.plugins[0] = ProgramBridgeEntry::from_wasm(owner.0.clone(), None, None, std::path::PathBuf::from("missing-paged-picker-guest.wasm"), manifest).unwrap();
        } else {
            shell.docs.session.as_mut().unwrap().instance_id += 1;
        }
        let receipts = shell.opening.poll_natural_actions(&shell.docs, &shell.plugins);
        assert!(receipts.is_empty(), "a stale owner must not publish a result or start a dialog");
        assert!(shell.opening.pending_natural_actions.is_empty());
        assert!(shell.opening.natural_actions.is_empty());
    }
}

#[test]
fn a_picked_file_retains_the_instance_present_when_the_picker_opened() {
    let mut shell = session_shell();
    let session = shell.docs.session.as_mut().expect("session");
    let owner = (session.plugin_id.clone(), session.instance_id);
    let controller_id = session.app.controller_id.clone();
    session.instance_id = session.instance_id.checked_add(1).expect("replacement");
    let picked = PickedImport {
        #[cfg(not(target_arch = "wasm32"))]
        native_catalog: None,
        owner: owner.clone(),
        controller_id,
        import_action: "importFile".into(),
        args: None,
        opened: vec![OpenedFile { name: "original.obj".into(), contents: "file".into() }],
        multiple: false,
        refusal: None,
    };
    assert!(shell.opening.begin_import_transfer(picked, None, &mut shell.chrome, Locale::En));
    let transfer = shell.opening.import_transfers.front().expect("queued import");
    assert_eq!(transfer.owner, owner);
    assert!(shell.docs.action_session_for_owner(transfer.chunks.front().expect("chunk"), &shell.plugins, Some((&owner.0, owner.1))).is_none());
}

/// 🚧️ LAW: a refused pick starts no import and tells the person, in the interface language, which file was refused and why.
#[test]
fn a_refused_pick_is_told_to_the_person_in_both_languages() {
    for (locale, expected) in [(Locale::En, "“big.step” exceeds the 8.0 MiB limit for this import."), (Locale::De, "„big.step“ überschreitet die Grenze von 8,0 MiB für diesen Import.")] {
        let mut shell = session_shell();
        let session = shell.docs.session.as_ref().expect("session");
        let owner = (session.plugin_id.clone(), session.instance_id);
        let picked = PickedImport { owner, controller_id: "test.controller".into(), import_action: "importFile".into(), args: None, opened: Vec::new(), multiple: false, refusal: Some(FileOpenRefusal { notice: "import-size-limit", file: "big.step".into(), maximum_bytes: Some(8_388_608) }), #[cfg(not(target_arch = "wasm32"))] native_catalog: None };
        assert!(shell.opening.begin_import_transfer(picked, None, &mut shell.chrome, locale));
        assert!(shell.opening.import_transfers.is_empty(), "a refusal imports nothing");
        let notice = shell.chrome.transient_notice().expect("told");
        assert_eq!((notice.message.as_str(), notice.code.as_deref(), notice.severity), (expected, Some("shell.documentTransfer.import-size-limit"), semio_framework::Severity::Error));
    }
}

/// ⚖️ LAW (React's `importOpenedFilesV1` + `documentTransferTasksV1` on wgpu): a picked import is ONE running task in the Task
/// Manager — its files, lane and owner, a progress bar of the chunks delivered and "Cancel <files>" (en/de) — and keeps the
/// settle pump owed; a Cancel before any chunk reached the guest drops it with the `import-cancelled` notice and no
/// `importAbort`, a Cancel after one arms the app's `importAbort {}` exactly once, and "No task is running." returns.
#[test]
fn a_picked_import_is_a_cancellable_task_that_frees_a_started_import() {
    let (mut shell, id) = importing_shell();
    let transfer = shell.opening.import_transfers.front().expect("the import").clone();
    assert!(transfer.total > 2 && transfer.delivered == 0 && transfer.file == "a.obj, b.obj", "every file's chunks wait in order: {transfer:?}");
    let runs: Vec<_> = transfer.chunks.iter().map(|chunk| chunk.args.as_ref().and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_RUN)).and_then(semio_framework::DslValue::as_str)).collect();
    assert!(runs[0].is_some() && runs[..runs.len() - 1].iter().all(|run| *run == runs[0]) && runs.last() == Some(&None));
    assert!(PointerCtx::of(&mut shell).settle_pump_pending(), "a waiting import is work the settle pump owes");
    let body = serde_json::to_value(shell.opening.build_task_manager_ui(&shell.prefs)).expect("the Task Manager body serializes");
    let text = body.to_string();
    for expected in ["Running tasks", "a.obj, b.obj · Document import · test · Running", &format!("os.task-manager.progress.documentTransfer:{id}"), &format!("os.task-manager.cancel.documentTransfer:{id}"), "Cancel a.obj, b.obj", "cancelImportTransfer"] {
        assert!(text.contains(expected), "the Task Manager shows {expected:?}: {text}");
    }
    shell.prefs.locale_id = "de".into();
    let german = serde_json::to_value(shell.opening.build_task_manager_ui(&shell.prefs)).expect("serializes").to_string();
    assert!(german.contains("Laufende Aufgaben") && german.contains("a.obj, b.obj abbrechen") && german.contains("Dokumentimport"), "{german}");
    shell.prefs.locale_id = "en".into();

    assert!(SessionCtx::of(&mut shell).cancel_import_transfer(id).is_some());
    assert!(shell.opening.import_transfers.is_empty() && !shell.settle.deferred_actions.iter().any(|action| action.action == IMPORT_ABORT_ACTION_ID), "nothing reached the guest, nothing to free");
    let notice = shell.chrome.transient_notice().expect("told");
    assert_eq!((notice.message.as_str(), notice.code.as_deref()), ("Import of “a.obj” cancelled.", Some("shell.documentTransfer.import-cancelled")));
    assert!(serde_json::to_value(shell.opening.build_task_manager_ui(&shell.prefs)).expect("serializes").to_string().contains("No task is running."));

    let (mut shell, id) = importing_shell();
    let transfer = shell.opening.import_transfers.front_mut().unwrap();
    let run = transfer.chunks.front().unwrap().args.as_ref().unwrap().get(semio_framework::kernel::IMPORT_ARGUMENT_RUN).unwrap().as_str().unwrap().to_string();
    let owner = transfer.owner.clone();
    transfer.staging = Some((run.clone(), "importFile".into()));
    transfer.delivered = 1;
    let cancelled = SessionCtx::of(&mut shell).cancel_import_transfer(id).unwrap();
    let (control, observed_owner) = cancelled.staging.unwrap();
    assert_eq!(observed_owner, owner);
    assert_eq!(control.action, semio_framework::kernel::CANCEL_FILE_IMPORT_STAGING_ACTION_ID);
    assert_eq!(control.args.as_ref().unwrap().get("importRun").and_then(semio_framework::DslValue::as_str), Some(run.as_str()));
    assert!(!shell.settle.deferred_actions.iter().any(|action| action.action == IMPORT_ABORT_ACTION_ID));

    let (mut shell, id) = importing_shell();
    shell.opening.import_transfers.front_mut().expect("the import").delivered = 1;
    shell.opening.import_transfers.front_mut().expect("the import").guest_delivered = 1;
    assert!(SessionCtx::of(&mut shell).cancel_import_transfer(id).is_some());
    let aborts: Vec<(String, Value)> = shell.settle.deferred_actions.iter().filter(|action| action.action == IMPORT_ABORT_ACTION_ID).map(|action| (action.controller_id.clone(), args_of(action))).collect();
    assert_eq!(aborts, [("test.controller".to_string(), serde_json::json!({}))], "a started import is freed once, without a reason");
    assert!(SessionCtx::of(&mut shell).cancel_import_transfer(id).is_none(), "a cancelled import is gone");
}

#[test]
fn a_failed_later_file_frees_a_started_document_import() {
    let (mut shell, _) = importing_shell();
    let transfer = shell.opening.import_transfers.front_mut().unwrap();
    let mut last = transfer.chunks.pop_back().unwrap();
    last.controller_id = "missing.controller".into();
    transfer.chunks.clear();
    transfer.chunks.push_back(last);
    transfer.delivered = 1;
    transfer.guest_delivered = 1;
    let next = transfer.clone();
    shell.opening.import_transfers.push_back(next);
    semio_framework_async::block_on(PointerCtx::of(&mut shell).step_import_transfers());
    assert_eq!(shell.opening.import_transfers.len(), 1, "the next transfer waits for cleanup");
    let aborts: Vec<_> = shell.settle.deferred_actions.iter().filter(|action| action.action == IMPORT_ABORT_ACTION_ID).collect();
    assert_eq!(aborts.len(), 1);
    assert_eq!(aborts[0].controller_id, "test.controller");
}

#[test]
fn a_failed_later_file_reservation_frees_a_started_document_import() {
    let (mut shell, _) = importing_shell();
    let transfer = shell.opening.import_transfers.front_mut().unwrap();
    transfer.guest_delivered = 1;
    let semio_framework::DslValue::Object(fields) = transfer.chunks.front_mut().unwrap().args.as_mut().unwrap() else { panic!("chunk arguments") };
    fields.iter_mut().find(|(key, _)| key == semio_framework::kernel::IMPORT_ARGUMENT_RUN).unwrap().1 = semio_framework::DslValue::String(String::new());
    semio_framework_async::block_on(PointerCtx::of(&mut shell).step_import_transfers());
    assert!(shell.opening.import_transfers.is_empty());
    assert_eq!(shell.settle.deferred_actions.iter().filter(|action| action.action == IMPORT_ABORT_ACTION_ID).count(), 1);
}

#[test]
fn catalog_handoff_keeps_the_same_task_cancel_target() {
    let law: serde_json::Value = serde_json::from_str(include_str!("catalog-task-handoff.json")).unwrap();
    let mut shell = session_shell();
    let session = shell.docs.session.as_ref().expect("session");
    let owner = (session.plugin_id.clone(), session.instance_id);
    let controller_id = session.app.controller_id.clone();
    let prior = law["readTask"].as_u64().unwrap();
    shell.opening.import_transfer_next = law["nextTask"].as_u64().unwrap();
    let picked = || PickedImport {
        owner: owner.clone(), controller_id: controller_id.clone(), import_action: "importFile".into(), args: None,
        opened: vec![OpenedFile { name: "catalog.puzzle-catalog.zip".into(), contents: "{}".into() }], multiple: false, refusal: None,
        #[cfg(not(target_arch = "wasm32"))]
        native_catalog: None,
    };
    assert!(shell.opening.begin_import_transfer(picked(), Some(prior), &mut shell.chrome, Locale::En));
    assert_eq!(shell.opening.import_transfers.front().unwrap().id, prior);
    assert!(!shell.opening.begin_import_transfer(picked(), Some(prior), &mut shell.chrome, Locale::En));
    assert!(shell.opening.begin_import_transfer(picked(), None, &mut shell.chrome, Locale::En));
    assert!(SessionCtx::of(&mut shell).cancel_import_transfer(prior).is_some());
    assert_eq!(shell.opening.import_transfers.front().unwrap().id, law["nextTask"].as_u64().unwrap());
}

#[test]
fn a_guarded_file_is_counted_only_after_its_terminal() {
    let (mut shell, _) = importing_shell();
    let transfer = shell.opening.import_transfers.front_mut().unwrap();
    transfer.pick_sequence = Some("7".into());
    transfer.staging = Some(("run".into(), "importFile".into()));
    let owner = transfer.owner.clone();
    SessionCtx::of(&mut shell).settle_pick_file(&owner, "6", true);
    assert_eq!(shell.opening.import_transfers.front().unwrap().guest_delivered, 0);
    SessionCtx::of(&mut shell).settle_pick_file(&owner, "7", true);
    let transfer = shell.opening.import_transfers.front().unwrap();
    assert_eq!(transfer.guest_delivered, 1);
    assert!(transfer.staging.is_none());
    SessionCtx::of(&mut shell).settle_pick_file(&owner, "7", false);
    let transfer = shell.opening.import_transfers.front().unwrap();
    assert!(transfer.cancel_requested);
    assert!(transfer.chunks.is_empty());
}

/// 🛑️ A guarded cancellation keeps the transfer until the outstanding file settles.
#[test]
fn guarded_cancel_waits_for_the_exact_file_terminal() {
    let (mut shell, _) = importing_shell();
    let owner = shell.opening.import_transfers.front().unwrap().owner.clone();
    let sequence = shell.opening.pick_schedule.allocate(&owner, true).unwrap();
    assert!(shell.opening.pick_schedule.admit(&owner, &sequence));
    assert!(shell.opening.pick_schedule.track(&owner, 4, 2, &sequence, semio_renderer_wgpu_shell_doc_open::PickOperationStage::File));
    let transfer = shell.opening.import_transfers.front_mut().unwrap();
    transfer.pick_sequence = Some(sequence.clone());
    let id = transfer.id;
    assert!(SessionCtx::of(&mut shell).cancel_import_transfer(id).is_some());
    let transfer = shell.opening.import_transfers.front().unwrap();
    assert!(transfer.cancel_requested);
    assert!(transfer.chunks.is_empty());
    assert!(shell.opening.pick_schedule.busy(&owner));
    assert!(shell.opening.pick_schedule.complete(&owner, 4, 2, false).is_some());
    SessionCtx::of(&mut shell).settle_pick_file(&owner, &sequence, false);
    assert!(shell.opening.import_transfers.front().unwrap().cancel_requested);
    assert!(!shell.opening.pick_schedule.busy(&owner));
}

/// ⚖️ LAW (`RequestMediaFrames` host cancel): the frames one decoded video yields — each `frameAction`, then `doneAction` —
/// are ONE running "Video frames" task in the Task Manager (en/de) that keeps the settle pump owed and dispatches in order; a
/// Cancel after a frame reached the guest drops the rest (the `doneAction` never fires) and arms the app's `importAbort {}`
/// once, telling the person by the video's name; an empty answer (no pick) starts nothing.
#[test]
fn a_decoded_video_is_a_cancellable_task_that_frees_a_started_stream() {
    let (mut shell, _) = importing_shell();
    shell.opening.import_transfers.clear();
    assert!(!shell.opening.begin_media_frames_transfer("test.controller".into(), Vec::new(), ("test".into(), 1)), "no pick, no task");
    let frame = |action: &str, index: usize| ActionDescriptor { controller_id: "test.controller".into(), action: action.into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "name": "clip.mp4", "index": index }) };
    let owner = shell.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id)).expect("session");
    assert!(shell.opening.begin_media_frames_transfer("test.controller".into(), vec![frame("importVideoFramePayload", 0), frame("importVideoFramePayload", 1), frame("importVideoDone", 2)], owner));
    let transfer = shell.opening.import_transfers.front().expect("the stream").clone();
    assert_eq!((transfer.lane, transfer.file.as_str(), transfer.total, transfer.chunks.back().map(|last| last.action.as_str())), (TransferLane::VideoFrames, "clip.mp4", 3, Some("importVideoDone")), "every frame, then done, waits in order: {transfer:?}");
    assert!(PointerCtx::of(&mut shell).settle_pump_pending(), "a waiting stream is work the settle pump owes");
    let text = serde_json::to_value(shell.opening.build_task_manager_ui(&shell.prefs)).expect("serializes").to_string();
    for expected in ["clip.mp4 · Video frames · test · Running", &format!("os.task-manager.cancel.documentTransfer:{}", transfer.id), "Cancel clip.mp4"] {
        assert!(text.contains(expected), "the Task Manager shows {expected:?}: {text}");
    }
    shell.prefs.locale_id = "de".into();
    assert!(serde_json::to_value(shell.opening.build_task_manager_ui(&shell.prefs)).expect("serializes").to_string().contains("clip.mp4 · Videobilder · test · Läuft"));
    shell.prefs.locale_id = "en".into();
    shell.opening.import_transfers.front_mut().expect("the stream").delivered = 1;
    shell.opening.import_transfers.front_mut().expect("the stream").guest_delivered = 1;
    assert!(SessionCtx::of(&mut shell).cancel_import_transfer(transfer.id).is_some());
    assert!(shell.opening.import_transfers.is_empty() && !shell.settle.deferred_actions.iter().any(|action| action.action == "importVideoDone"), "the rest of the stream is dropped");
    assert_eq!(shell.settle.deferred_actions.iter().filter(|action| action.action == IMPORT_ABORT_ACTION_ID).count(), 1, "a started stream is freed once");
    assert_eq!(shell.chrome.transient_notice().map(|notice| notice.message.clone()).as_deref(), Some("Import of “clip.mp4” cancelled."));
}
//#endregion 📥️ImportTransfer

//#region 🍔️ContextMenuReason
/// ⚖️ LAW (F7 on wgpu — React's menu focusable-when-disabled, the `RowAction::disabled_because` contract): a disabled
/// context-menu row carries its producer reason from the spec, stays reachable by the arrow keys (only separators are
/// skipped; digit ordinals still count enabled rows), paints its reason beside its label, and is projected as a focusable
/// `menuitem` that is `disabled`, not actionable and described by its reason; Enter and its activation fire nothing and keep
/// the menu open, while an enabled row stays actionable.
#[test]
fn a_disabled_context_menu_row_is_reachable_and_tells_its_reason() {
    let paste = shell_context_menu_item_from_spec(semio_ui_layout::layout::ContextMenuItemSpec { id: "menu.paste".into(), label: Some("Paste".into()), action: Some("paste".into()), ..Default::default() }.disabled_because("The clipboard is empty".into()), "ctrl", false);
    assert_eq!((paste.disabled, paste.reason.as_deref(), paste.painted_label()), (true, Some("The clipboard is empty"), "Paste \u{b7} The clipboard is empty".to_string()));
    let action = |verb: &str| Some(ActionDescriptor { controller_id: "ctrl".into(), action: verb.into(), args: None });
    let items = vec![
        ContextMenuItem { id: "menu.copy".into(), label: "Copy".into(), action: action("copy"), ..Default::default() },
        ContextMenuItem { id: "menu.rule".into(), separator: true, ..Default::default() },
        paste,
        ContextMenuItem { id: "menu.cut".into(), label: "Cut".into(), action: action("cut"), ..Default::default() },
    ];
    assert_eq!(context_menu_move_active(&items, &[0], true), vec![2], "the arrow skips the separator and reaches the disabled row");
    assert_eq!(context_menu_move_active(&items, &[2], true), vec![3]);
    assert_eq!(context_menu_path_for_ordinal(&items, &[], 2), Some(vec![3]), "ordinals count enabled rows only");

    let mut shell = session_shell();
    shell.input.context_menu = Some(ContextMenuState { items: items.clone(), active: vec![2], ..Default::default() });
    assert!(matches!(shell.input.context_menu_handle_key(semio_ui_wgpu_input::KeyAction::Enter), ContextMenuKeyOutcome::Ignored), "Enter on a disabled row fires nothing");
    assert!(shell.input.context_menu.is_some(), "and keeps the menu open");

    let menu = shell.input.context_menu.clone().expect("open");
    let (mut draw, mut atlas, icons, theme) = (DrawList::default(), FontAtlas::builtin(), IconAtlas::default(), Theme::default());
    let mut input = InputState::<ActionDescriptor>::default();
    render_context_menu_level(&mut draw, &mut atlas, &icons, &mut input, &theme, &menu, &menu.items, &[], 0.0, 0.0, 800.0, 600.0);
    let hits = input.staged_hits().to_vec();
    let paste_hit = hits.iter().find(|hit| hit.control_id.as_deref() == Some("menu.paste")).expect("the disabled row is a hit target");
    assert!(paste_hit.event.is_none(), "that fires nothing");
    let nodes = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(&hits);
    let node = |key: &str| nodes.iter().find(|node| node.key == key).unwrap_or_else(|| panic!("`{key}` is projected"));
    let disabled = node("menu.paste");
    assert_eq!((disabled.role.as_str(), disabled.label.as_deref(), disabled.description.as_deref(), disabled.disabled, disabled.actionable, disabled.focusable), ("menuitem", Some("Paste"), Some("The clipboard is empty"), true, false, true));
    let enabled = node("menu.copy");
    assert_eq!((enabled.label.as_deref(), enabled.description.as_deref(), enabled.disabled, enabled.actionable), (Some("Copy"), None, false, true));

    let consumed = semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_shell_hit(paste_hit, &InputState::<ActionDescriptor>::default())).expect("activating a disabled row never errors");
    assert!(consumed && shell.input.context_menu.is_some() && shell.settle.deferred_actions.iter().all(|action| action.action != "paste"), "its activation fires nothing and keeps the menu open");
}
//#endregion 🍔️ContextMenuReason
