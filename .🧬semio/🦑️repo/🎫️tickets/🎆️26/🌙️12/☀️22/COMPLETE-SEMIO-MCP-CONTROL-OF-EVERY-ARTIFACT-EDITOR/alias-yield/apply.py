#!/usr/bin/env python3
"""🔗️ An unfunded shared-alias duplicate yields without effect instead of refusing, so a turn's rest never fails an edit.

Usage: apply.py --root <tree> [--check]
"""
import argparse
import pathlib

BASE = "🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️allocation-return/🔗️shared/📦️original/"
EDITS = [
    (BASE + "🦀️.rs", 'return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original alias duplicate metadata is not funded"))}', "return Ok(crate::RetainedCloneStep::Progress(Default::default()))}"),
    (BASE + "🧪️tests/🦀️.rs", "#[test]fn original_election_and_whole_payload_handback_deny_every_unfunded_axis_without_effects(){", '''#[test]fn original_duplicate_yields_under_every_unfunded_axis_without_effects(){
 let storage=storage(73u64);let d=SharedOriginalStorage::<u64>::duplicate_demand();let q=storage.duplicate_work_demand().unwrap();
 for axis in 0..4{let mut g=grant(d);let maximum=if axis==3{q-1}else{q};match axis{0=>g.maximum_items=0,1=>g.maximum_copy_bytes=d.copy_bytes-1,2=>g.maximum_depth=0,_=>{}}let mut alias=None;let(turn,_,heap)=turned(g,maximum,|effect|storage.duplicate_into(&mut alias,effect));assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap().progress(),RetainedCloneProgress::default(),"axis {axis} yields");assert!(alias.is_none());assert_eq!(heap,(0,0));assert_eq!(storage.aliases(),1);let next=duplicate(&storage);assert_eq!(storage.aliases(),2,"axis {axis}: the next funded turn duplicates exactly once");assert!(matches!(next.retire(),SharedOriginalRelease::Alias));assert_eq!(storage.aliases(),1);}
 let SharedOriginalRelease::Original(owner)=storage.retire()else{panic!("unique original")};drop(owner);
}

#[test]fn original_election_and_whole_payload_handback_deny_every_unfunded_axis_without_effects(){'''),
]

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
parser.add_argument("--check", action="store_true")
arguments = parser.parse_args()
texts = {}
for name, old, new in EDITS:
    path = pathlib.Path(arguments.root) / name
    text = texts.get(path) or path.read_text()
    marker = "original_duplicate_yields_under_every_unfunded_axis_without_effects"
    applied = marker in text if marker in new else old not in text and "duplicate metadata is not funded" not in text
    if not applied:
        assert text.count(old) == 1, f"anchor moved: {old[:60]}"
        text = text.replace(old, new)
    texts[path] = text
if not arguments.check:
    for path, text in texts.items():
        path.write_text(text)
print("checked" if arguments.check else "applied")
