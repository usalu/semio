"""🚧️ Brings `assert_every_declared_action_has_a_handler` from the live framework into the frozen copy ~/.rb/rm.
Usage (repo root, under build.lock): python3 -I <this file> apply <backup dir> | restore <backup dir>"""
import pathlib
import shutil
import sys

BASE = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws"
LAWS = f"{BASE}/👯️paired-apps-history-and-convergence-laws/🦀️.rs"
ROOT = f"{BASE}/🦀️.rs"
NAME = "assert_every_declared_action_has_a_handler"

mode, backup = sys.argv[1], pathlib.Path(sys.argv[2])
frozen = pathlib.Path.home() / ".rb/rm"
if mode == "restore":
    for index, file in enumerate((LAWS, ROOT)):
        saved = backup / str(index)
        if saved.exists():
            shutil.copyfile(saved, frozen / file)
    sys.exit(0)
if NAME in (frozen / LAWS).read_text():
    sys.exit(0)
live = pathlib.Path(LAWS).read_text()
start = live.index("/// 🚧️ No declared verb leads nowhere")
end = live.index("\n}\n", start) + 3
root = (frozen / ROOT).read_text()
marker = "    assert_undo_redo_round_trip, paired_apps,"
assert marker in root
for index, file in enumerate((LAWS, ROOT)):
    shutil.copyfile(frozen / file, backup / str(index))
with (frozen / LAWS).open("a") as laws:
    laws.write("\n" + live[start:end])
(frozen / ROOT).write_text(root.replace(marker, f"    {NAME}, assert_undo_redo_round_trip, paired_apps,", 1))
