#!/usr/bin/env python3
"""📦️ A history replacement's binary receiver keeps its cursor behind its own funded allocation, so its shell is born within one page.

Usage: cursor-box.py --root <tree> [--check]
"""
import argparse
import pathlib

STORE = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/"
BIN = STORE + "🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/🔢️binary/🦀️.rs"

RELEASE = """
 /// ♻️ Returns the terminal cursor's own allocation without running the drop of an owner that already closed.
 fn release_cursor(&mut self){if let Some(cursor)=self.cursor.take(){let raw=Box::into_raw(cursor).cast::<ManuallyDrop<M::Receiving>>();drop(unsafe{Box::from_raw(raw)});}}
"""

EDITS = [
    (BIN, "cursor:ManuallyDrop<Option<M::Receiving>>,", "cursor:ManuallyDrop<Option<Box<M::Receiving>>>,", 1),
    (BIN, "Phase::Admit=>RetirementDemand{depth:1,..Default::default()},", "Phase::Admit=>RetirementDemand{copy_bytes:size_of::<M::Receiving>(),capacity_bytes:size_of::<M::Receiving>(),depth:1,..Default::default()},", 1),
    (BIN, "close_header::<Option<M::Receiving>>()", "RetirementDemand{release_bytes:size_of::<M::Receiving>(),depth:1,..Default::default()}", 2),
    (BIN, "match turn.result?{Some((cursor,p))=>{*self.cursor=Some(cursor);self.phase=Phase::Receive;p},", "match turn.result?{Some((cursor,mut p))=>{*self.cursor=Some(Box::new(cursor));p.copied_bytes+=d.copy_bytes;p.retained_capacity_bytes+=d.capacity_bytes;self.phase=Phase::Receive;p},", 1),
    (BIN, "if cursor.terminal_is_empty(){if let Some(cursor)=self.cursor.take(){std::mem::forget(cursor);}self.phase=Phase::Authority;unit()}", "if cursor.terminal_is_empty(){self.release_cursor();self.phase=Phase::Authority;RetainedCloneProgress{released_bytes:d.release_bytes,..unit()}}", 1),
    (BIN, "if cursor.terminal_is_empty(){if let Some(cursor)=self.cursor.take(){std::mem::forget(cursor);}return Ok(unit());}", "if cursor.terminal_is_empty(){self.release_cursor();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:d.release_bytes,..Default::default()}));}", 1),
    (BIN, " pub fn ready(&self)->bool{!self.taking_owned&&", RELEASE.lstrip("\n") + " pub fn ready(&self)->bool{!self.taking_owned&&", 1),
]

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
parser.add_argument("--check", action="store_true")
arguments = parser.parse_args()
texts = {}
for name, old, new, count in EDITS:
    path = pathlib.Path(arguments.root) / name
    text = texts.get(path) or path.read_text()
    if new not in text:
        assert text.count(old) == count, (name[-90:], old[:70], text.count(old))
        text = text.replace(old, new)
    texts[path] = text
if not arguments.check:
    for path, text in texts.items():
        path.write_text(text)
print("checked" if arguments.check else "applied")
