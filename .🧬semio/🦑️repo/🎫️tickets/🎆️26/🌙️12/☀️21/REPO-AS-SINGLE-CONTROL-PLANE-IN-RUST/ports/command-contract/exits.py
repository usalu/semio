"""🚥️ Writes `exits.json`: the remaining exit numbers outside the build library, one decision per source line."""
import json, pathlib, re, sys

here = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(here))
from owners import owners, root  # noqa: E402

HOME = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
RUNTIME = "⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs"
DECISIONS = {
    RUNTIME: {624: "Usage", 628: "Usage", 632: "Usage", 799: "Cancelled", 809: "Usage", 924: "Failed"},
    "⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs": {153: "Failed"},
    "📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧭️ownership/🏃️worker/🦀️.rs": {57: "Usage", 62: "Done", 63: "Cancelled"},
    "📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🔬️observation/🦀️.rs": {141: "Usage", 147: "Cancelled", 149: "Failed", 162: "Cancelled"},
    "🖥️server/🎛️coordinator/🚪️entrypoint/🦀️.rs": {13: "Failed"},
    "🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs": {263: "Deferred"},
    "🧪️test/🏃️runner/🦀️.rs": {267: "Usage", 274: "Usage", 281: "Usage", 288: "Usage", 293: "Usage", 340: "Usage", 343: "Failed"},
}
"""Whole-line rewrites that are not a plain number swap."""
LINES = {
    "🎛️dashboard/🌀️daemon/🧠️supervisor/🦀️.rs": {47: "const SIGKILL_EXIT: i32 = semio_framework_repo_outcome::SIGNAL_EXIT_BASE + 9;", 48: "const TIME_LIMIT_EXIT: i32 = semio_framework_repo_outcome::Outcome::TimedOut.exit();"},
}
NUMBER = re.compile(r"((?:process::exit|\bfinish|ExitCode::from|return Some|=> Some|=> return Some)\(\s*)(\d+)(\s*\))")
edits, problems, manifests = [], [], set()
owned = owners()
for name in sorted({*DECISIONS, *LINES}):
    path = HOME / name
    lines = path.read_text(encoding="utf8").split("\n")
    planned = {}
    for number, outcome in DECISIONS.get(name, {}).items():
        old = lines[number - 1]
        found = list(NUMBER.finditer(old))
        if not found:
            problems.append(f"{name}:{number}: {old.strip()[:80]}")
            continue
        match = found[-1]
        cast = " as u8" if "ExitCode::from(" in match[1] else ""
        planned[old] = old[: match.start(2)] + f"semio_framework_repo_outcome::Outcome::{outcome}.exit(){cast}" + old[match.end(2):]
    for number, text in LINES.get(name, {}).items():
        old = lines[number - 1]
        planned[old] = old[: len(old) - len(old.lstrip())] + text
    edits += [{"file": name, "whole": True, "old": old, "new": new, "count": lines.count(old)} for old, new in planned.items()]
    if path not in owned:
        problems.append(f"{name}: no crate reaches it")
    manifests |= owned.get(path, set())
if problems:
    print(*problems, sep="\n")
    sys.exit(1)
if "--apply" not in sys.argv:
    print("checked, nothing written (--apply writes)")
    sys.exit(0)
(here / "exits.json").write_text(json.dumps({"edits": edits, "crates": sorted(str(manifest.relative_to(HOME)) for manifest in manifests)}, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
print(len(edits), "lines,", len(manifests), "manifests")
