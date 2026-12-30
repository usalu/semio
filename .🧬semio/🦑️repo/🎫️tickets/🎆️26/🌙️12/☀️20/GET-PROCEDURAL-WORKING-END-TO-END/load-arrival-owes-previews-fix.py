#!/usr/bin/env python3
"""🛬️ A finished load, restore or replacement arms the pending-effects poll (all trees, exact anchors)."""
import json, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance"
JOBS = f"{P}/📄️docs/🦠️envelope/📥️staging/🦠️envelope-jobs/🦀️.rs"
TRAVEL = f"{P}/📄️docs/🦠️envelope/📥️staging/⏪️time-travel/🦀️.rs"
APP = f"{P}/🔌️plugin-app-impl/🦀️.rs"
CASES = f"{P}/📄️docs/🦠️envelope/📥️staging/⏪️time-travel/🛬️document-arrival.json"
ROUTE = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎁️contributions-route/🦀️.rs"


def once(text, old, new, label):
    if new in text:
        return text
    if text.count(old) != 1:
        sys.exit(f"anchor {label}: found {text.count(old)} times")
    return text.replace(old, new, 1)


def jobs(text):
    if "document_was_blocking" in text:
        return text
    field = "    pub poll_snapshot_read: Option<store::os_store::snapshot_read::FrontierRead<A::Snapshot>>,\n"
    text = once(text, field, field + "    /// 🛬️ Whether the document was still loading or being replaced at the last maintenance turn.\n    pub document_was_blocking: bool,\n", "jobs.field")
    return once(text, "            poll_snapshot_read: None,\n", "            poll_snapshot_read: None,\n            document_was_blocking: false,\n", "jobs.new")


ARRIVAL = '''
/// 🛬️ True exactly once, on the first turn after a load, restore or replacement stopped blocking.
pub fn document_arrived(was_blocking: &mut bool, blocking: bool) -> bool {
    std::mem::replace(was_blocking, blocking) && !blocking
}

#[cfg(test)]
mod document_arrival_laws {
    /// ⚖️ LAW: each finished load is reported once, however many turns it took, and a quiet document never.
    #[test]
    fn a_finished_load_is_reported_exactly_once() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🛬️document-arrival.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let mut was = false;
            let arrived: Vec<bool> = row["blocking"].as_array().unwrap().iter().map(|turn| super::document_arrived(&mut was, turn.as_bool().unwrap())).collect();
            let expected: Vec<bool> = row["arrived"].as_array().unwrap().iter().map(|turn| turn.as_bool().unwrap()).collect();
            assert_eq!(arrived, expected, "{}", row["name"]);
        }
    }
}
'''

ROWS = [
    {"name": "a document that never loads is never reported", "blocking": [False, False], "arrived": [False, False]},
    {"name": "a load over several turns is reported on the first free turn only", "blocking": [True, True, False, False], "arrived": [False, False, True, False]},
    {"name": "a second load is reported again", "blocking": [True, False, True, False], "arrived": [False, True, False, True]},
]


def travel(text):
    if "take_document_arrival" in text:
        return text
    head = "    /// 🚧️ Whether pending effects must wait for the current document and its replacement custody to settle.\n"
    text = once(text, head, "    /// 🛬️ Whether a load, restore or replacement of the document finished since the last maintenance turn.\n    pub fn take_document_arrival(&mut self) -> bool {\n        let blocking = self.document_blocks_pending_effects();\n        document_arrived(&mut self.document_was_blocking, blocking)\n    }\n\n" + head, "travel.method")
    return text.rstrip("\n") + "\n" + ARRIVAL


def app(text):
    old = "    fn take_mounted_pending_effects_retry(&mut self,instance_id:u32)->bool{self.tools.live_runtime_instance_id==Some(instance_id)&&A::take_mounted_pending_effects_retry(instance_id)}\n"
    new = "    fn take_mounted_pending_effects_retry(&mut self,instance_id:u32)->bool{let arrived=self.ingest.take_document_arrival();self.tools.live_runtime_instance_id==Some(instance_id)&&(A::take_mounted_pending_effects_retry(instance_id)|arrived)}\n"
    return once(text, old, new, "app.retry")


def route(text):
    if "previews_owed" in text:
        return text
    old = "            if self.invalidation.changed {\n                owner.owe_attached_previews_carrying("
    new = """            let previews_owed = {
                let (mut sessions, _) = owner.parts()?;
                windows.iter().any(|(window_id, _, target)| sessions.get_mut(*target).window_tick_owed(window_id))
            };
            if self.invalidation.changed || previews_owed {
                owner.owe_attached_previews_carrying("""
    return once(text, old, new, "route.owe")


def main():
    check = "--check" in sys.argv
    for tree in [Path(a) for a in sys.argv[1:] if a != "--check"] or TREES:
        outputs = {path: edit((tree / path).read_text()) for path, edit in ((JOBS, jobs), (TRAVEL, travel), (APP, app), (ROUTE, route))}
        outputs[CASES] = json.dumps(ROWS, indent=2) + "\n"
        for path, text in outputs.items():
            target = tree / path
            if target.exists() and target.read_text() == text:
                continue
            print(f"{tree.name}: {'would write' if check else 'wrote'} {path[-80:]}")
            if not check:
                if str(tree).startswith(str(HOME / ".l/3f08/c")):
                    sys.exit("sealed captures are read only")
                target.write_text(text)


main()
