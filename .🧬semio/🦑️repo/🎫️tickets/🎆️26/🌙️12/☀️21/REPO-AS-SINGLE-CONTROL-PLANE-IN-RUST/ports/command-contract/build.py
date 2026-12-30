"""🚥️ Writes `build.json`: the exit numbers of the build library replaced by outcomes, one decision per source line."""
import json, pathlib, re, sys

here = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(here))
from owners import owners, root  # noqa: E402

HOME = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
B = "📚️library/🏗️build/"
U, F, D, C, V, R, L, T = "Usage", "Failed", "Done", "Cancelled", "Unavailable", "Refused", "Deferred", "TimedOut"
"""Each row: file below the build library, then `line number -> outcome per number on that line, in order`."""
DECISIONS = {
    "⌨️command/🦀️cargo/🦀️.rs": {65: [U], 69: [U], 70: [U], 81: [V], 89: [R]},
    "🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🦀️.rs": {20: [U], 21: [L]},
    "🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🏅️ranking/🦀️.rs": {50: [U], 52: [U]},
    "🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🦀️.rs": {103: [U], 104: [U]},
    "🌡️host-capacity/⌨️command/🏃️run/supervisor.rs": {73: [C]},
    "🌡️host-capacity/⌨️command/🦀️.rs": {172: [U], 176: [U], 182: [U], 186: [U], 195: [U], 197: [V], 199: [F]},
    "📥️source/🔏️closure/🧱️materialization/🦀️.rs": {44: [U]},
    "📥️source/🔬️observation/🦀️.rs": {60: [C], 62: [U], 65: [U], 67: [U], 68: [U], 69: [U], 70: [C], 80: [C], 86: [C]},
    "📸️snapshot/📋️inventory/🦀️.rs": {410: [U], 411: [U], 412: [U]},
    "🔒️leases/⌨️command/🦀️.rs": {137: [F], 142: [F]},
    "🔧️tools/🐙️semio/🔑️action-key/🦀️.rs": {96: [C], 98: [U], 102: [F], 106: [U], 107: [U], 108: [D], 109: [C], 110: [F]},
    "🔬️typecheck/⚙️compiler/🦀️.rs": {138: [F], 166: [U]},
    "🕸️graph/🏭️native-producer/⌨️command/🦀️.rs": {111: [C]},
    "🕸️graph/🔍️projection/📡️worker/🦀️.rs": {105: [F], 109: [F], 133: [U], 144: [U], 187: [U], 195: [C], 198: [U]},
    "🗂️queries/current_plan.rs": {264: [D]},
    "🚉️land/🗃️staging/⌨️command/🦀️.rs": {254: [U]},
    "🚢️fleet-status/⌨️command/🦀️.rs": {103: [F]},
    "🚢️fleet-status/📝️worker-report/🦀️.rs": {80: [T]},
    "🚢️fleet-status/📥️readers/🧭️native/🦀️.rs": {129: [T]},
    "🚧️limits/⌨️command/🦀️.rs": {96: [U], 99: [U], 104: [V], 106: [D], 110: [U], 122: [U], 123: [U], 124: [U], 131: [C], 135: [C], 144: [F], 145: [C]},
    "🚧️limits/📁️inventory/🦀️.rs": {254: [U]},
    "🛫️prelaunch/🦀️.rs": {359: [U]},
    "🛰️serve/⌨️command/🦀️.rs": {202: [V], 246: [C], 247: [C]},
    "🦀️test-rust/⌨️command/🦀️.rs": {132: [F], 155: [F], 173: [C], 178: [F], 182: [C], 184: [C], 199: [U], 211: [U], 219: [U], 228: [C], 247: [C], 250: [C]},
    "🧩️units/📁️inventory/🦀️.rs": {197: [C], 200: [U], 202: [C], 203: [U], 204: [U], 213: [C]},
    "🧹️cache-gc/📋️status/⌨️command/🦀️.rs": {24: [U], 26: [D], 91: [U]},
    "🩺️doctor/⌨️command/🦀️.rs": {180: [U], 194: [V], 195: [U]},
    "🩺️preflight/⌨️command/🦀️.rs": {217: [V]},
}
NUMBER = re.compile(r"((?:process::exit|\bfinish|ExitCode::from|return Some|=> Some|=> return Some)\(\s*)(\d+)(\s*\))")
edits, problems, manifests = {}, [], set()
owned = owners()
for name, rows in DECISIONS.items():
    path = HOME / B / name
    lines = path.read_text(encoding="utf8").split("\n")
    for number, outcomes in rows.items():
        old = lines[number - 1]
        matches = [match for match in NUMBER.finditer(old) if not old[: match.start()].endswith("Some(2 | ")]
        if len(matches) < len(outcomes):
            problems.append(f"{name}:{number}: {old.strip()[:80]}")
            continue
        new, shift = old, 0
        for match, outcome in zip(matches[-len(outcomes):], outcomes):
            text = f"semio_framework_repo_outcome::Outcome::{outcome}.exit()"
            start, end = match.start(2) + shift, match.end(2) + shift
            new, shift = new[:start] + text + new[end:], shift + len(text) - (end - start)
        entry = edits.setdefault((B + name, old), {"file": B + name, "whole": True, "old": old, "new": new, "count": lines.count(old)})
        if entry["new"] != new:
            problems.append(f"{name}:{number}: the same line was decided twice")
    manifests |= owned.get(path, set())
    if path not in owned:
        problems.append(f"{name}: no crate reaches it")
if problems:
    print(*problems, sep="\n")
    sys.exit(1)
crates = sorted(str(manifest.relative_to(HOME)) if manifest.is_relative_to(HOME) else "../" * 0 + str(manifest) for manifest in manifests)
if "--apply" not in sys.argv:
    print("checked, nothing written (--apply writes)")
    sys.exit(0)
(here / "build.json").write_text(json.dumps({"edits": list(edits.values()), "crates": crates}, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
print(len(edits), "lines,", len(crates), "manifests")
print(*crates, sep="\n")
