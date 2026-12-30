"""📦️ Stage the pinned renderer cohort without promoting the Pages checkout."""
from argparse import ArgumentParser
from difflib import SequenceMatcher
from hashlib import sha256
from pathlib import Path
import json
import runpy

TICKET = Path(__file__).resolve().parent
stage = runpy.run_path(str(TICKET / "stage-accessibility-update.py"))
globals_ = stage["main"].__globals__
workspace = stage["WORKSPACE"]
snapshot = Path.home() / ".l/3f08/c/fc995e2cba31"
generated = TICKET / "🗑️generated"
generated.mkdir(exist_ok=True)
base = workspace / "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports"
files = [base / name for name in ("🟦️.tsx", "🖼️raster/🟦️.ts", "🖋️drawing/🟦️.ts", "✂️section-cut/🟦️.ts")]
parser = ArgumentParser()
parser.add_argument("--reuse-overlay", metavar="SHA256")
args = parser.parse_args()
manifest = generated / "renderer-overlay.json"
if args.reuse_overlay:
    if sha256(manifest.read_bytes()).hexdigest() != args.reuse_overlay:
        raise ValueError("Pinned renderer overlay was changed")
else:
    old = json.loads((TICKET / "browser-handover-clean.json").read_text())
    old.pop("version")
    rows = [old]
    for path in files:
        relative = path.relative_to(workspace).as_posix()
        before = (snapshot / relative).read_text()
        after = path.read_text()
        source, result = before.splitlines(keepends=True), after.splitlines(keepends=True)
        matcher = SequenceMatcher(None, source, result, autojunk=False)
        groups = list(matcher.get_grouped_opcodes(3))
        current = before
        replacements = []
        for group in reversed(groups):
            first, last = group[0], group[-1]
            left, right = first[1], last[2]
            start, end = first[3], last[4]
            while True:
                oldpart = "".join(source[left:right])
                newpart = "".join(result[start:end])
                if oldpart and current.count(oldpart) == 1: break
                if left == 0 and right == len(source): raise ValueError(f"non-unique patch for {relative}")
                if left > 0: left -= 1; start -= 1
                if right < len(source): right += 1; end += 1
            current = current.replace(oldpart, newpart, 1)
            replacements.append({"before": oldpart, "after": newpart})
        if current != after: raise ValueError(f"patch result mismatch for {relative}")
        rows.append({"path": relative, "baseSha256": sha256(before.encode()).hexdigest(), "resultSha256": sha256(after.encode()).hexdigest(), "replacements": replacements})
    manifest.write_text(json.dumps({"version": 2, "patches": rows}, ensure_ascii=False))
globals_["SOURCES"] += files
globals_["OUTPUT"] = generated
globals_["stage_paths"] = lambda checkpoint, inputs: (generated / "r", generated / "p", checkpoint)
globals_["BASELINE"] = workspace.parent / "3d-to-2d.semio-tech.com/.semio-site.json"
globals_["BASELINE_SHA"] = "a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673"
stage["main"](["--current-library", "--site-snapshot", str(snapshot), "--site-patch", str(manifest), "--stage-checkpoint", str(generated / "renderer-stage.json")])
