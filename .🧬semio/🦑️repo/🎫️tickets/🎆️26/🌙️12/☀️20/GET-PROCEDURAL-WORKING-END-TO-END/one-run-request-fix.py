#!/usr/bin/env python3
"""🎟️ A gesture never asks for a second run start (2D and 3D, all trees, exact anchors)."""
import json, re, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
ANY = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/{}/🏅️standards/🔖️1/🪆️subsets/✳️any"
MARK = "request_preview_run"


def fail(label, found):
    sys.exit(f"anchor {label}: found {found} times")


def once(text, old, new, label):
    if text.count(old) != 1:
        fail(label, text.count(old))
    return text.replace(old, new, 1)


HELPER = '''
/// 🙋️ How many gestures an unanswered run request survives before the next one asks again, so a refused or lost request never holds the previews for good.
pub const PREVIEW_EVAL_REQUEST_PATIENCE: u8 = 8;

/// 🎟️ The one run action a gesture asks for while no run is live or asked for: a settled run that is not yet finalized still holds the lane, so it is finalized and the poll starts the next one.
fn request_preview_run(link: &mut PreviewEvalRunLink) -> Effect {
    let (request, asked, action, args) = match link.unfinalized {
        Some((run, generation)) => (PreviewEvalRunRequest::Finalize, Some((run, generation)), semio_framework_tool_run::TOOL_RUN_FINALIZE_ACTION_ID, semio_framework_value::DslValue::object([(semio_framework_tool_run::TOOL_RUN_ARG_RUN_ID.to_string(), semio_framework_value::DslValue::String(run.to_string())), (semio_framework_tool_run::TOOL_RUN_ARG_GENERATION.to_string(), semio_framework_value::DslValue::uint(u64::from(generation)))])),
        None => (PreviewEvalRunRequest::Start, None, semio_framework_tool_run::TOOL_RUN_START_ACTION_ID, semio_framework_value::DslValue::object([(semio_framework_tool_run::TOOL_RUN_ARG_TOOL_ID.to_string(), semio_framework_value::DslValue::String(PREVIEW_EVAL_TOOL_ID.into()))])),
    };
    link.requested = Some((request, asked));
    run_action_effect(action, args)
}
'''


def addressing(text, label):
    if MARK in text:
        return text
    text = once(text, "    link.requested = None;\n    link.wake();\n", """    if link.requested.is_some() {
        link.unanswered = link.unanswered.saturating_add(1);
    }
    if link.requested.is_none() || link.unanswered > PREVIEW_EVAL_REQUEST_PATIENCE {
        link.requested = None;
        link.unanswered = 0;
    }
    link.wake();
""", f"{label}.owe")
    start = re.compile(r"    if !windows\.is_empty\(\) && servable && !woken && link\.requested\.is_none\(\)[^\n]*\{\n.*?\n    \}\n", re.S)
    if len(start.findall(text)) != 1:
        fail(f"{label}.gesture-start", len(start.findall(text)))
    text = start.sub("    if !windows.is_empty() && servable && !woken && link.requested.is_none() {\n        emit.effects.push(request_preview_run(link));\n    }\n", text)
    document = re.compile(r"    if unserved\.is_empty\(\) && link\.port\.is_none\(\) && !link\.keep_alive && link\.requested\.is_none\(\)\{\n.*?\n    \}\n", re.S)
    if len(document.findall(text)) > 1:
        fail(f"{label}.document-start", len(document.findall(text)))
    text = document.sub("    if unserved.is_empty() && link.port.is_none() && !link.keep_alive && link.requested.is_none(){\n        effects.push(request_preview_run(link));\n    }\n", text)
    owe = text.find("\npub fn owe_attached_previews(")
    end = text.find("\n}\n", owe)
    if owe < 0 or end < 0:
        fail(f"{label}.helper", 0)
    return text[: end + 3] + HELPER + text[end + 3 :]


def run_job(text, label):
    if "link.unfinalized" in text:
        return text
    text = once(text, "    pub(crate) requested: Option<(PreviewEvalRunRequest, Option<(u64, u32)>)>,\n", """    pub(crate) requested: Option<(PreviewEvalRunRequest, Option<(u64, u32)>)>,
    /// 🧾️ The settled run the host has not finalized yet: it is not terminal, so a start sent now would be refused as busy.
    pub(crate) unfinalized: Option<(u64, u32)>,
    /// ⏳️ The gestures that landed since the pending request was asked for.
    pub(crate) unanswered: u8,
""", f"{label}.fields")
    text = once(text, "            link.job_identity = Some(identity);\n", """            link.job_identity = Some(identity);
            link.unfinalized = None;
            if matches!(link.requested, Some((PreviewEvalRunRequest::Start, _))) {
                link.requested = None;
            }
""", f"{label}.job-new")
    text, settles = re.subn(r"(?m)^( +)link\.settled = Some\((.*)\);\n", lambda m: f"{m[0]}{m[1]}link.unfinalized = link.settled;\n", text)
    if settles < 1:
        fail(f"{label}.settle", settles)
    return once(text, "    let identity = run.map(|run| (run.identity.id.run, run.identity.generation));\n", """    let identity = run.map(|run| (run.identity.id.run, run.identity.generation));
    if state != Some(ToolRunState::Complete) && link.port.is_none() {
        link.unfinalized = None;
    }
""", f"{label}.poll")


CASES = [
    {"id": "gestures-while-a-start-is-pending", "live": False, "settledRun": False, "gestures": 5, "gestureActions": ["toolRunStart"], "pollActions": None},
    {"id": "gestures-during-a-live-run", "live": True, "settledRun": False, "gestures": 5, "gestureActions": [], "pollActions": None},
    {"id": "gestures-at-the-end-of-a-run", "live": False, "settledRun": True, "gestures": 5, "gestureActions": ["toolRunFinalize"], "pollActions": ["toolRunStart"]},
    {"id": "an-unanswered-request-is-asked-again-after-the-patience", "live": False, "settledRun": False, "gestures": 10, "gestureActions": ["toolRunStart", "toolRunStart"], "pollActions": None},
]

LAW_2D = '''
/// ⚖️ LAW: however many gestures land, one run is asked for at a time, and every owed window settles.
#[test]
fn gestures_never_ask_for_a_second_run() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔁️regesture.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let id = text(&row["id"]);
        let mut sessions = Sessions::new();
        let mut link = PreviewEvalRunLink::default();
        let windows: Vec<PreviewEvalWindow<'_>> = vec![("left", "generation2d-preview", PreviewEvalTarget::Document), ("right", "generation2d-preview", PreviewEvalTarget::Document)];
        settle_windows(&mut sessions, &windows);
        if row["live"].as_bool().unwrap() {
            link.port = Some(semio_plugin::ToolRunJobPort::default());
        }
        if row["settledRun"].as_bool().unwrap() {
            link.settled = Some((1, 0));
            link.unfinalized = Some((1, 0));
        }
        let action = |effect: &Effect| match effect {
            Effect::DispatchAction { action, .. } => action.clone(),
            other => panic!("{id}: only run actions, found {other:?}"),
        };
        let mut asked = Vec::new();
        for _ in 0..row["gestures"].as_u64().unwrap() {
            let mut emit = semio_plugin::Emit::<u8>::default();
            emit.artifact_mutations = vec![0_u8];
            owe_attached_previews_for_mutations(sessions.parts(), &mut link, &windows, &[], &mut emit, tick_grant()).expect("the previews are owed");
            asked.extend(emit.effects.iter().map(action));
        }
        let expected = |key: &str| row[key].as_array().unwrap().iter().map(|value| text(value).to_string()).collect::<Vec<_>>();
        assert_eq!(asked, expected("gestureActions"), "{id}: gesture actions");
        if !row["pollActions"].is_null() {
            let current = unmoved(&mut link, &windows);
            let run = run_view(&serde_json::json!({ "run": 1, "generation": 0, "state": "finalized" }));
            let effects = preview_eval_run_effects(sessions.parts(), &mut link, &windows, &current, run.as_ref().map(ToolRunView::poll_view), true);
            if let Some(run) = run {
                retire_run(run);
            }
            assert_eq!(effects.iter().map(action).collect::<Vec<_>>(), expected("pollActions"), "{id}: poll actions");
        }
        for (window_id, _, target) in &windows {
            let mut parts = sessions.parts();
            assert!(parts.get_mut(*target).window_tick_owed(window_id), "{id}: {window_id} stays owed");
        }
        settle_windows(&mut sessions, &windows);
        for (window_id, _, target) in &windows {
            let mut parts = sessions.parts();
            assert!(!parts.get_mut(*target).window_tick_owed(window_id), "{id}: {window_id} settles");
        }
        sessions.retire();
    }
}
'''

LAW_3D = '''
/// ⚖️ LAW: however many gestures land, one run is asked for at a time, and every owed window settles.
#[test]
fn gestures_never_ask_for_a_second_run() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔁️regesture.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let id = text(&row["id"]);
        let mut session = FlowEvalSession::new();
        let mut link = PreviewEvalRunLink::default();
        let windows: [(&str, &'static str); 2] = [("left", "procedural-preview"), ("right", "procedural-preview")];
        let settle = |session: &mut FlowEvalSession| {
            for (window_id, _) in &windows {
                session.arm_window_tick(window_id, tick_grant()).expect("the window tick arms");
                session.begin_window_tick(window_id, tick_grant()).expect("the window tick begins");
                session.note_window_tick_outcome(window_id, false, tick_grant()).expect("the window tick outcome is noted");
            }
        };
        settle(&mut session);
        if row["live"].as_bool().unwrap() {
            link.port = Some(semio_plugin::ToolRunJobPort::default());
        }
        if row["settledRun"].as_bool().unwrap() {
            link.settled = Some((1, 0));
            link.unfinalized = Some((1, 0));
        }
        let action = |effect: &Effect| match effect {
            Effect::DispatchAction { action, .. } => action.clone(),
            other => panic!("{id}: only run actions, found {other:?}"),
        };
        let mut asked = Vec::new();
        for _ in 0..row["gestures"].as_u64().unwrap() {
            let mut emit = semio_plugin::Emit::<u8>::default();
            emit.artifact_mutations = vec![0_u8];
            owe_attached_previews_for_mutations(&mut session, &mut link, &windows, &[], &mut emit, tick_grant()).expect("the previews are owed");
            asked.extend(emit.effects.iter().map(action));
        }
        let expected = |key: &str| row[key].as_array().unwrap().iter().map(|value| text(value).to_string()).collect::<Vec<_>>();
        assert_eq!(asked, expected("gestureActions"), "{id}: gesture actions");
        if !row["pollActions"].is_null() {
            let run = run_view(&serde_json::json!({ "run": 1, "generation": 0, "state": "finalized" }));
            let effects = preview_eval_run_effects(&mut session, &mut link, &windows, run.as_ref().map(ToolRunView::poll_view), true, PreviewEvalDocumentStamp::default());
            if let Some(run) = run {
                retire_run(run);
            }
            assert_eq!(effects.iter().map(action).collect::<Vec<_>>(), expected("pollActions"), "{id}: poll actions");
        }
        for (window_id, _) in &windows {
            assert!(session.window_tick_owed(window_id), "{id}: {window_id} stays owed");
        }
        settle(&mut session);
        for (window_id, _) in &windows {
            assert!(!session.window_tick_owed(window_id), "{id}: {window_id} settles");
        }
        session.retire_cold();
    }
}
'''

SURFACES = [("🌀️generation2d", "🧵️preview-eval/🦀️.rs", LAW_2D), ("🧊️generation3d", "🧵️preview-eval/🪟️window-addressing/🦀️.rs", LAW_3D)]


def main():
    check = "--check" in sys.argv
    trees = [Path(a) for a in sys.argv[1:] if a != "--check"] or TREES
    for tree in trees:
        outputs = {}
        for artifact, address, law in SURFACES:
            root = tree / ANY.format(artifact)
            label = f"{tree.name}.{artifact[-12:]}"
            outputs[root / address] = addressing((root / address).read_text(), label)
            job = root / "🧵️preview-eval/⏯️tool-run/🦀️.rs"
            outputs[job] = run_job(job.read_text(), label)
            unit = root / "🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs"
            text = unit.read_text()
            outputs[unit] = text if "gestures_never_ask_for_a_second_run" in text else text.rstrip("\n") + "\n" + law
            outputs[root / "🧪️tests/🧫️fixtures/🔁️regesture.json"] = json.dumps(CASES, indent=2) + "\n"
        for target, text in outputs.items():
            if target.exists() and target.read_text() == text:
                continue
            print(f"{tree.name}: {'would write' if check else 'wrote'} {str(target).split('🗿️artifacts/')[1]}")
            if not check:
                if str(tree).startswith(str(HOME / ".l/3f08/c")):
                    sys.exit("sealed captures are read only")
                target.write_text(text)


main()
