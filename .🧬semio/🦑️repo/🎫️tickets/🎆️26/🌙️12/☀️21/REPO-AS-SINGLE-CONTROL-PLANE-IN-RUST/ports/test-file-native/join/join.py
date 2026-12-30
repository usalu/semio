"""🤝️ Second patch after wire.py: joins identical native test-file runs on the existing serial lane. `--check` only reports."""
import pathlib
import shutil
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE
while not (ROOT / "🧰️framework").is_dir():
    ROOT = ROOT.parent
BUILD = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
NATIVE = BUILD / "🔬️test-file/🏃️native"
PLAN = BUILD / "🗂️queries/current_plan.rs"
LANE = BUILD / "🗂️queries/direct_lane.rs"

EDITS = [
    (PLAN, "mod direct_lane;", "pub(in crate::repo_cli) mod direct_lane;"),
    (PLAN, "static MACHINE_WIDE:", "/// 🗣️ The lane messages and the waiting line of one language, for a route that joins runs of its own.\npub(in crate::repo_cli) fn lane_texts(language: &str) -> (Value, &'static str) {\n    (DIRECT[\"sharing\"][language].clone(), DIRECT[\"waiting\"][language].as_str().unwrap_or_default())\n}\n\nstatic MACHINE_WIDE:"),
    (LANE, "pub(super) type Environment<'a>", "pub(in crate::repo_cli) type Environment<'a>"),
    (LANE, "pub(super) struct Claim {", "pub(in crate::repo_cli) struct Claim {"),
    (LANE, "pub(super) fn work_class(", "pub(in crate::repo_cli) fn work_class("),
    (LANE, "pub(super) fn hold(", "pub(in crate::repo_cli) fn hold("),
    (LANE, "pub(super) fn estimate(", "pub(in crate::repo_cli) fn estimate("),
]


def main() -> int:
    check = "--check" in sys.argv
    texts = {path: path.read_text(encoding="utf-8") for path in {edit[0] for edit in EDITS}}
    missing = []
    for path, old, new in EDITS:
        if new in texts[path]:
            continue
        if texts[path].count(old) != 1:
            missing.append(f"{path.relative_to(ROOT)}: {old!r} found {texts[path].count(old)} times")
            continue
        texts[path] = texts[path].replace(old, new)
    native = NATIVE / "🦀️.rs"
    applied = "mod join;" in native.read_text(encoding="utf-8")
    command = ["patch", "--forward", "--silent", str(native), str(HERE / "native.diff")]
    if not applied and subprocess.run([*command[:1], "--dry-run", *command[1:]]).returncode != 0:
        missing.append("native.diff no longer fits 🏃️native/🦀️.rs")
    if missing:
        print("\n".join(missing), file=sys.stderr)
        return 1
    if check:
        print("applicable")
        return 0
    shutil.copytree(HERE / "files", NATIVE, dirs_exist_ok=True)
    if not applied:
        subprocess.run([*command[:1], "--no-backup-if-mismatch", *command[1:]], check=True)
    for path, text in texts.items():
        if path.read_text(encoding="utf-8") != text:
            path.write_text(text, encoding="utf-8")
    print("joined")
    return 0


if __name__ == "__main__":
    sys.exit(main())
