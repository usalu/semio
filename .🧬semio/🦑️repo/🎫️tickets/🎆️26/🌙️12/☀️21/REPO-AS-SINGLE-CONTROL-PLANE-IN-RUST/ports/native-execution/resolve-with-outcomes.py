#!/usr/bin/env python3
"""🪡️ Resolves the three hand-merged files of merge-with-outcomes.py: python3 -I resolve-with-outcomes.py <scratch folder>/merged  (the runtime schema is generated afterwards)"""
import re, sys
from pathlib import Path

build = Path(sys.argv[1]) / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
BLOCK = re.compile(r"^<<<<<<< .*?\n(.*?)^\|\|\|\|\|\|\| .*?\n(.*?)^=======\n(.*?)^>>>>>>> .*?\n", re.S | re.M)


def resolve(name, edits, choose=lambda theirs, mine: mine):
    path = build / name
    text, count = BLOCK.subn(lambda found: choose(found[1], found[3]), path.read_text("utf-8"))
    for old, new in edits:
        assert text.count(old) == 1, (name, old, text.count(old))
        text = text.replace(old, new)
    path.write_text(text, "utf-8")
    print(count, "blocks", name)


resolve("🕸️graph/🏭️native-producer/targets.rs", [
    ('replay_admitted(target: &Value) -> Result<Value, String>', 'replay_admitted(target: &Value) -> Result<Value, Fault>'),
    ('admitted_outputs(target.as_object().cloned().ok_or("target object")?)', 'admitted_outputs(target.as_object().cloned().ok_or_else(|| FAULTS.fault("graph.target-not-object"))?)'),
    ("fn admitted_outputs(mut target: Target) -> Result<Target, String>", "fn admitted_outputs(mut target: Target) -> Result<Target, Fault>")])
resolve("🕸️graph/🧱️native-stage/native.rs", [('return Err("Build command Source escapes workspace".into());', 'return Err(FAULTS.fault("graph.command-source-outside"));')])
resolve("📤️arguments/🟨️.mjs", [('paths.isAbsolute(local))throw Error("Build command Source escapes workspace")', 'paths.isAbsolute(local))throw graphFaultV1("graph.command-source-outside")')],
        lambda theirs, mine: theirs + mine if "import {graphFaultV1}" in theirs else mine)
