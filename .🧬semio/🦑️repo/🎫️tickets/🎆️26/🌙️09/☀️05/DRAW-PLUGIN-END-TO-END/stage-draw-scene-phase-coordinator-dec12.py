"""🎬 Reconcile pure vector phase extraction on the coordinator scene owner."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


def sha(body):
    return hashlib.sha256(body).hexdigest()


def phase_dispatch(source):
    start = source.index(" fn step(", source.index("impl<'a> DocumentVectorJob<'a>"))
    end = source.index(" pub fn failure_pending", start)
    return start, end, source[start:end]


def reinline(dispatch):
    start = dispatch.index("  match self.progress.phase{\n")
    end = dispatch.index(" #[inline(never)]\n",start)
    arms = [("preparing", "preparation"), ("tracing","trace"), ("text","text"), ("algorithms","boolean")]
    effects = []
    for phase, helper in arms:
        method = dispatch.index(f" fn advance_{helper}(", end)
        first = dispatch.index("\n",method) + 1
        final = dispatch.index("\n  Ok(())\n }\n",first)
        body = dispatch[first:final]
        if "\n" in body:
            raise ValueError(f"{helper} changed structure")
        call = "document,work,effect" if helper == "preparation" else "work,effect"
        if f'   "{phase}"=>self.advance_{helper}({call})?,' not in dispatch[:end]:
            raise ValueError(f"{phase} changed routing")
        effects.append(f'   "{phase}"=>{{{body.strip()}}}\n')
    return dispatch[:start] + "  match self.progress.phase{\n" + "".join(effects) + "   _=>{}\n  }Ok(())\n }\n"


g = Path(sys.argv[1]) / "🗑️generated"
evidence = json.loads((g / "draw-release-vector-reconciliation-dec12.json").read_text())
path, row = next((name, row) for name, row in evidence["paths"].items() if name.endswith("🎬️scene/📋️prepare/🦀️.rs"))
with zipfile.ZipFile(g / "draw-release-vector-coordinator-dec12.zip") as coordinator:
    upstream = coordinator.read("peer/" + row["peer"])
with zipfile.ZipFile(g / "draw-vector-phase-frames-3cde7d2fd0f7.zip") as staged:
    candidate = staged.read("tree/" + path)
if sha(upstream) != row["peer"] or sha(candidate) != row["proposed"]:
    raise ValueError("The scene input no longer matches the captured evidence")
previous = upstream.decode()
lo, hi, inline = phase_dispatch(previous)
_, _, extracted = phase_dispatch(candidate.decode())
if reinline(extracted) != inline:
    raise ValueError("Phase extraction changes the coordinator step or phase effects")
composed = (previous[:lo] + extracted + previous[hi:]).encode()
assert sha(composed) != row["peer"]
manifest = {
    "version": 1,
    "id": "draw-scene-phase-coordinator-dec12",
    "lane": "agent",
    "title": "Split Draw Vector Phases on Coordinator Source",
    "bases": {path: row["peer"]},
    "deletes": [],
}
with zipfile.ZipFile(g / "draw-scene-phase-coordinator-dec12.zip", "x", zipfile.ZIP_DEFLATED) as stage:
    for name, body in {"stage.json": json.dumps(manifest, ensure_ascii=False).encode(), "tree/" + path: composed}.items():
        stage.writestr(zipfile.ZipInfo(name), body, compress_type=zipfile.ZIP_DEFLATED)
with (g / "draw-scene-phase-coordinator-dec12.rs").open("xb") as witness:
    witness.write(composed)
print(json.dumps({"base": row["peer"], "sha256": sha(composed), "path": path}, ensure_ascii=False))
