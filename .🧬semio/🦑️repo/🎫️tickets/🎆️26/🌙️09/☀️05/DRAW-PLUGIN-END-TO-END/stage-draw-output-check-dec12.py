"""Stage the guarded Draw output patches for repository-owned checks."""

import hashlib
import json
from pathlib import Path
import re
import sys

ticket = Path(__file__).parent
name = sys.argv[1]
assert name in {"expq", "expb", "expc", "exps", "insp", "undo", "undo2", "undo3", "undo4", "undo5", "undo6", "undo7", "undo8", "query", "query2", "svgcompact"}
scratch = {"exps": ".cache/draw-svg-stage", "insp": ".cache/draw-inspector-stage", "undo": ".cache/draw-undo-stage", "undo2": ".cache/draw-undo-stage-2", "undo3": ".cache/draw-undo-stage-3", "undo4": ".cache/draw-undo-stage-4", "undo5": ".cache/draw-undo-stage-5", "undo6": ".cache/draw-undo-stage-6", "undo7": ".cache/draw-undo-stage-7", "undo8": ".cache/draw-undo-stage-8", "query": ".cache/draw-query-stage", "query2": ".cache/draw-query-stage-2", "svgcompact": ".cache/dsv"}
stage = Path(scratch[name]).resolve() if name in scratch else ticket / "🗑️generated" / name
patches = [ticket / name for name in sys.argv[2:]]
workspace = Path.cwd()
sources = {}


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


for patch in patches:
    sections = re.split(r"^--- (a/.+|/dev/null)\n", patch.read_text(), flags=re.MULTILINE)
    assert not sections[0] and len(sections) > 1
    for origin, section in zip(sections[1::2], sections[2::2], strict=True):
        first, rest = section.split("\n", 1)
        assert first.startswith("+++ b/")
        name = first.removeprefix("+++ b/")
        path = Path(name)
        assert not path.is_absolute() and ".." not in path.parts
        if origin == "/dev/null":
            assert name not in sources and not (workspace / path).exists()
            prior, current = None, b""
        else:
            assert origin == f"a/{name}"
            if name in sources:
                prior, current = sources[name]
            else:
                prior = current = (workspace / path).read_bytes()
        hunks = re.split(r"^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@[^\n]*\n", rest, flags=re.MULTILINE)
        assert not hunks[0]
        lines = current.decode().splitlines(keepends=True)
        changed = []
        cursor = 0
        for start, hunk in zip(hunks[1::2], hunks[2::2], strict=True):
            offset = max(0, int(start) - 1)
            if len(patches) == 1:
                assert offset >= cursor
            before = [line[1:] for line in hunk.splitlines(keepends=True) if line[0] in " -"]
            after = [line[1:] for line in hunk.splitlines(keepends=True) if line[0] in " +"]
            if lines[offset:offset + len(before)] != before:
                possible = [index for index in range(cursor, len(lines)) if lines[index:index + len(before)] == before]
                assert len(possible) == 1, (name, start, possible)
                offset = possible[0]
            assert offset >= cursor
            changed.extend(lines[cursor:offset])
            changed.extend(after)
            cursor = offset + len(before)
        changed.extend(lines[cursor:])
        sources[name] = (prior, "".join(changed).encode())

if stage.name == "expq":
    sources = {name: pair for name, pair in sources.items() if "/🎞️media/" in name}

assert sources and not stage.exists()
for name, (prior, _) in sources.items():
    path = workspace / name
    assert (not path.exists() if prior is None else path.read_bytes() == prior)

for name in sources:
    assert len(str(stage / "tree" / name).encode("utf-16-le")) // 2 <= 256, name
stage.mkdir()
bases = {}
for name, (prior, after) in sources.items():
    out = stage / "tree" / name
    assert len(str(out)) <= 256, out
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(after)
    bases[name] = digest(prior) if prior is not None else None
    print(name, bases[name], digest(after))

manifest = {"version": 1, "id": "draw-" + stage.name, "lane": "agent", "title": "Draw Path Simplification" if stage.name == "draw-inspector-stage" else "Draw Held Snapshot Undo" if stage.name.startswith("draw-undo-stage") else "Draw Query Geometry" if stage.name.startswith("draw-query-stage") else "Draw Segmented Export", "bases": bases, "deletes": []}
(stage / "stage.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
