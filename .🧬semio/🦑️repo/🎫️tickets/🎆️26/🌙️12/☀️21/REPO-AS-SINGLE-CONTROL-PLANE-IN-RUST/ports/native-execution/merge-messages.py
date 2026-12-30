#!/usr/bin/env python3
"""🔀️ Takes sentences that changed on live into the two message files of patch 24, without touching the entries of the patch: python3 -I merge-messages.py <repository> <copy> <patch> <new folder>"""
import json, shutil, subprocess, sys
from pathlib import Path

live, copy, patch, out = map(Path, sys.argv[1:5])
G = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/"


def flat(value, at=()):
    if isinstance(value, (dict, list)):
        for key, row in value.items() if isinstance(value, dict) else enumerate(value):
            yield from flat(row, (*at, key))
    else:
        yield at, value


for name in ("🗣️messages/🧬️schema/🔣️.json", "🧬️schema/🗜️runtime/🔣️.json"):
    file = G + name
    before = out / "before" / file
    before.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(copy / file, before)
    done = subprocess.run(["git", "apply", "-R", "--whitespace=nowarn", "--include=" + file, str(patch.resolve())], cwd=out / "before", capture_output=True, text=True, env={"PATH": "/usr/bin:/bin", "GIT_CEILING_DIRECTORIES": str(out.resolve())})
    assert done.returncode == 0, done.stderr
    base, mine, theirs = before.read_text("utf-8"), (copy / file).read_text("utf-8"), (live / file).read_text("utf-8")
    b, m, l = (dict(flat(json.loads(text))) for text in (base, mine, theirs))
    moved = [key for key in b.keys() | l.keys() if b.get(key) != l.get(key)]
    want = dict(m)
    for key in moved:
        assert key in b and key in l and m.get(key) == b[key], ("not a changed sentence alone", key)
        old, new = (json.dumps(row[key], ensure_ascii=False) for row in (b, l))
        found = [json.dumps(key[-1]) + gap + old for gap in (":", ": ") if mine.count(json.dumps(key[-1]) + gap + old) == 1]
        assert len(found) == 1, key
        mine = mine.replace(found[0], found[0][:-len(old)] + new)
        want[key] = l[key]
    assert dict(flat(json.loads(mine))) == want
    (out / "after" / file).parent.mkdir(parents=True, exist_ok=True)
    (out / "after" / file).write_text(mine, "utf-8")
    print(name, len(moved), "sentences:", sorted("/".join(map(str, key[-2:])) for key in moved))
