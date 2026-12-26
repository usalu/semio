#!/usr/bin/env python3
"""⏱️ A history preview step that delegates to its derived operation leaves the deadline poll to that operation, so one step polls once.

Usage: preview-poll.py --root <tree> [--check]
"""
import argparse
import pathlib

PREVIEW = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔭️history-preview/🦀️.rs"
OLD = "        if deadline()||retirement_grant.maximum_items==0{return Ok(ReplayStep::Pending(preview.progress));}\n"
NEW = """        let delegated=!preview.operation_adopted&&preview.operation_close.is_none()&&preview.displaced_operation.is_none()&&preview.derived_operation.as_ref().is_some_and(|owner|!owner.is_closing()&&!owner.is_finished());
        if retirement_grant.maximum_items==0||(!delegated&&deadline()){return Ok(ReplayStep::Pending(preview.progress));}
"""

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
parser.add_argument("--check", action="store_true")
arguments = parser.parse_args()
path = pathlib.Path(arguments.root) / PREVIEW
text = path.read_text()
if NEW not in text:
    assert text.count(OLD) == 1, text.count(OLD)
    text = text.replace(OLD, NEW)
if not arguments.check:
    path.write_text(text)
print("checked" if arguments.check else "applied")
