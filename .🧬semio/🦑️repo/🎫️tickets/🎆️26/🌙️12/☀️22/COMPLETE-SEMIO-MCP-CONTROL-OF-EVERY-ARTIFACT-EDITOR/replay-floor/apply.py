#!/usr/bin/env python3
"""📌️ The replay step floor quotes the smallest completing wallet, its law searches for it, and the batched law replays a quiet fixture.

Usage: apply.py --root <tree> [--check]
"""
import argparse
import pathlib

LAW = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay/🧪️tests/🔬️unit/🦀️.rs"
QUOTE = "🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs"
REPLAY = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay/🦀️.rs"
EDITS = [
    (LAW, '''    assert!(!completes_under(&source, step_items_floor() - 1).await, "one item below the documented floor never completes: the floor is stale");
''', '''    let mut least = step_items_floor();
    while least > 1 && completes_under(&source, least - 1).await {
        least -= 1;
    }
    assert_eq!(least, step_items_floor(), "the documented floor is the smallest wallet that completes");
'''),
    (LAW, "async fn source(name: &str, edits: usize, supersede: &[(usize, Option<i32>)]) -> Source {\n", '''async fn source(name: &str, edits: usize, supersede: &[(usize, Option<i32>)]) -> Source {
    source_of(name, edits, supersede, false).await
}

/// 🤫️ With `quiet` every mutation assigns, so the fixture's own domain code attaches no note and the replay allocates nothing beside its receipts.
async fn source_of(name: &str, edits: usize, supersede: &[(usize, Option<i32>)], quiet: bool) -> Source {
'''),
    (LAW, "if index == 0 { (vec![set(1)], vec![(true, 1)]) } else {", "if index == 0 { (vec![set(1)], vec![(true, 1)]) } else if quiet { (vec![set(index as i32), set(1)], vec![(true, index as i32), (true, 1)]) } else {"),
    (LAW, '''source("replay-batch-law", 24, &[(0, Some(10)), (5, Some(4))]).await;''', '''source_of("replay-batch-law", 24, &[(0, Some(10)), (5, Some(4))], true).await;'''),
    (QUOTE, "let items=super::OriginalNativeReceivingOutcome::<()>::placement().copied_items.checked_add(2).and_then(|n|reserve.items.checked_add(n)).ok_or_else(", "let items=reserve.items.checked_add(2).ok_or_else("),
    (QUOTE, "plus the control rows of the receiving scope that runs it (the Source outcome placement and two more).", "plus the two control rows of the receiving scope that runs it; the Source outcome placement is counted once, inside the reserve."),
    (REPLAY, '''pub fn artifact_store_replay_step_items_floor()->usize{
    semio_framework_job::original_construction_step_floor::<()>(semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:0})''', '''pub fn artifact_store_replay_step_items_floor()->usize{
    semio_framework_job::original_construction_step_floor::<()>(UNIT_CONSTRUCTION)'''),
    (REPLAY, "/// 🚧️ The code a replay refuses with when a construction's floor exceeds", '''/// 🧱️ The one-item construction every replay turn is priced by: the step floor and the refusal at admission quote this same demand.
const UNIT_CONSTRUCTION:semio_framework_job::OriginalConstructionDemand=semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:0};

/// 🚧️ The code a replay refuses with when a construction's floor exceeds'''),
    (REPLAY, "        let closing = unclaimed && (self.cancel_requested || stale);\n", '''        let closing = unclaimed && (self.cancel_requested || stale);
        if self.phase == Phase::ValidateEnvelope && !stale && !self.cancel_requested {
            if let Err(error) = refuse_below_ceiling::<()>(cx, UNIT_CONSTRUCTION) {
                self.original_failure = Some(error);
                self.phase = Phase::RetireFault;
                return Turn::Yield;
            }
        }
'''),
]

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
parser.add_argument("--check", action="store_true")
arguments = parser.parse_args()
texts = {}
for name, old, new in EDITS:
    path = pathlib.Path(arguments.root) / name
    text = texts.get(path) or path.read_text()
    if new not in text:
        assert text.count(old) == 1, f"anchor moved: {old[:60]}"
        text = text.replace(old, new)
    texts[path] = text
if not arguments.check:
    for path, text in texts.items():
        path.write_text(text)
print("checked" if arguments.check else "applied")
