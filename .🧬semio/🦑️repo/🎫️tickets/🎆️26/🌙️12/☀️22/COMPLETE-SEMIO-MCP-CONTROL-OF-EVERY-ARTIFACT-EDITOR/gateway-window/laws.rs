//! 🪟️ A folder document opened by its saved head answers as one loaded whole (design B, gateway side).
use super::*;

/// 📂️ A copy of one stored workspace folder, so that a second gateway reads the same records and ids.
fn copy_of(folder: &std::path::Path) -> semio_os_store_test_support::TempDir {
    fn copy(from: &std::path::Path, to: &std::path::Path) {
        std::fs::create_dir_all(to).expect("copy folder");
        for entry in std::fs::read_dir(from).expect("folder") {
            let entry = entry.expect("entry");
            match entry.file_type().expect("kind").is_dir() {
                true => copy(&entry.path(), &to.join(entry.file_name())),
                false => drop(std::fs::copy(entry.path(), to.join(entry.file_name())).expect("file")),
            }
        }
    }
    let target = semio_os_store_test_support::tempdir().expect("tempdir");
    copy(folder, target.path());
    target
}

/// 🔢️ The guest loads and the windowed ones among them.
fn loads(law: &HeadLaw) -> (u64, u64) {
    (law.probe.loads(), law.probe.windows())
}

/// ▶️ One step of a case; `None` when it answered, else the refusal's text.
fn step(law: &HeadLaw, step: &serde_json::Value, edits: &mut u64) -> Option<String> {
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let cancel = semio_framework_async::CancelToken::root_now();
    let stop = step["cancelAtProgress"].as_f64().map(|at| {
        let cancel = cancel.clone();
        semio_os_mcp_port::channel_port::ActivationScope::new(cancel.clone(), move |_, fraction| {
            if fraction >= at {
                cancel.cancel_now();
            }
        })
    });
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &law.principal, session: &law.session, scope: stop.as_ref().unwrap_or(&scope), now_ms: now_ms() };
    let verb = |verb: &str, args: serde_json::Value| {
        let history = law.workspace.artifact_history(&caller, HeadLaw::ARTIFACT, None, None)?;
        let decided = serde_json::from_value(history["revision"].clone()).expect("revision stamp");
        law.workspace.apply_artifact_history(&caller, HeadLaw::ARTIFACT, verb, args, Some(&decided))
    };
    let answered = match step["do"].as_str().expect("step") {
        "open" | "reopen" | "snapshot" => law.workspace.artifact_state(&caller, HeadLaw::ARTIFACT, &["document".to_string()], None, None, None, |_, _| {}),
        "edit" => {
            *edits += 1;
            law.commit(law.prepare(20 + 40 * *edits), &format!("window-{edits}"));
            Ok(serde_json::Value::Null)
        }
        "history_get" => law.workspace.artifact_history(&caller, HeadLaw::ARTIFACT, None, None),
        "checkout" => verb("checkoutCheckpoint", serde_json::json!({ "checkpointId": "cp-1" })),
        name => verb(name, serde_json::json!({})),
    };
    answered.err().map(|error| error.message)
}

/// 🌱️ The seeded folder of the fixture: its edits, one checkpoint, and a head.
fn seeded(seed: &serde_json::Value) -> HeadLaw {
    let law = HeadLaw::open();
    let mut edits = 0;
    for _ in 0..seed["edits"].as_u64().expect("edits") {
        edits += 1;
        law.commit(law.prepare(20 + 40 * edits), &format!("seed-{edits}"));
        if edits == seed["checkpointAfter"].as_u64().expect("checkpoint") {
            assert_eq!(step(&law, &serde_json::json!({ "do": "commitCheckpoint" }), &mut edits), None, "checkpoint");
        }
    }
    law.until("read a head", |law| law.probe.reads() >= 1);
    law.stays_quiet();
    law
}

/// 🩹️ Damages the stored log of `folder` as the case says.
fn damage(folder: &std::path::Path, kind: &str, schema: &str) {
    use semio_os_kernel::os_spr::history_damage;
    let storage = semio_os_kernel::sync::FolderEventLogStorage::new(folder.to_path_buf());
    let (pack, spr) = semio_framework_async::block_on(storage.read(HeadLaw::ARTIFACT)).expect("read").expect("stored pair");
    let damaged = match kind {
        "head" => semio_framework_async::block_on(history_damage::with_unreadable_head(&spr)),
        "head-older-version" => semio_framework_async::block_on(history_damage::with_foreign_fold_head(&spr)),
        "old-record" => semio_framework_async::block_on(history_damage::with_damaged_edit(&spr, 0)),
        other => panic!("no damage `{other}`"),
    }
    .expect("damage");
    semio_framework_async::block_on(storage.write(HeadLaw::ARTIFACT, schema, &pack, &damaged)).expect("write");
}

/// 📝️ The texts of the artifact's notices.
fn notices(law: &HeadLaw) -> String {
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &law.principal, session: &law.session, scope: &scope, now_ms: now_ms() };
    law.workspace.artifact_state(&caller, HeadLaw::ARTIFACT, &["notices".to_string()], None, None, None, |_, _| {}).expect("notices").to_string()
}

/// 🧪️ Every step of one case against a gateway that opens by the head and one that loads whole.
fn run(case: &serde_json::Value, source: &HeadLaw) {
    let name = case["name"].as_str().expect("name");
    let schema = source.workspace.installed_artifact_kinds().expect("kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note kind").schema;
    let (mine, twin) = (copy_of(source._root.path()), copy_of(source._root.path()));
    if let Some(kind) = case["damage"].as_str().filter(|kind| *kind != "no-head") {
        damage(mine.path(), kind, &schema);
    }
    let mut law = HeadLaw::open_at(mine);
    let whole = HeadLaw::open_at(twin);
    whole.probe.load_whole_only();
    let (mut edits, mut twin_edits) = (100, 100);
    for (index, one) in case["steps"].as_array().expect("steps").iter().enumerate() {
        if one["do"] == "reopen" {
            law = law.reopened();
        }
        let before = loads(&law);
        let refused = step(&law, one, &mut edits);
        let after = loads(&law);
        let expected = match one["loads"][0].as_str().expect("loads") {
            "window" => (1, 1),
            "whole" => (1, 0),
            _ => (0, 0),
        };
        assert_eq!((after.0 - before.0, after.1 - before.1), expected, "{name} step {index}: loads");
        if let Some(note) = one["note"].as_str() {
            assert!(notices(&law).contains(note), "{name} step {index}: note {note}");
        }
        match one["answer"].as_str() {
            Some(answer) => assert!(refused.as_deref().is_some_and(|text| text.contains(answer)), "{name} step {index}: {refused:?}"),
            None => {
                assert_eq!(refused, None, "{name} step {index}");
                assert_eq!(step(&whole, one, &mut twin_edits), None, "{name} step {index}: the whole twin");
            }
        }
    }
    if case["damage"] != "old-record" {
        let (seen, reference) = (law.state(), whole.state());
        assert_eq!(seen.2, reference.2, "{name}: document");
        assert_eq!(seen.1.as_array().map(Vec::len), reference.1.as_array().map(Vec::len), "{name}: history rows");
    }
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🧫️fixtures/history-window.json")).expect("fixture")
}

#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn a_window_opened_document_answers_as_a_whole_one() {
    let fixture = fixture();
    let seed = seeded(&fixture["seed"]);
    let without_head = HeadLaw::without_head();
    for case in fixture["cases"].as_array().expect("cases").iter().filter(|case| case["damage"] != "old-record") {
        run(case, if case["damage"] == "no-head" { &without_head } else { &seed });
    }
}

/// 🧨️ Red until a damaged old record is bound to the commit chain instead of its frame checksum (store).
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn a_damaged_old_record_leaves_the_document_open() {
    let fixture = fixture();
    let seed = seeded(&fixture["seed"]);
    for case in fixture["cases"].as_array().expect("cases").iter().filter(|case| case["damage"] == "old-record") {
        run(case, &seed);
    }
}
