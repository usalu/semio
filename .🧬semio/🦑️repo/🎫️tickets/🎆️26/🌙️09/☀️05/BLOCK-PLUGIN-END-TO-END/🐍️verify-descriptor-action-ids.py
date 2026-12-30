"""🪪️ Refuses a Block component descriptor whose editor action ids differ from the ids declared in Rust source."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(__file__).resolve().parents[7]
BLOCK = ROOT / "✏️s/🔌️plugins/🧱️block/🗿️artifacts"
DEFAULT = ROOT / "🌎️hub/🧩️compositions/🧱️block/🧩️component/🔣️.json"
EDITORS = {"block2d": "◻️2d", "block3d": "🧊️3d", "block5d": "🖐️5d"}
STANDARD = {"copy", "cut", "paste", "undo", "redo", "exportArtifactDocument", "importArtifactDocument"}
COMMAND = re.compile(r'"([A-Za-z0-9]+)"\s+as\s+"[A-Za-z0-9]+"\s*=>')
DECLARED = re.compile(r'\.(?:app_command|command|destructive_command)\(\s*"([A-Za-z0-9]+)"')


def source_ids(folder):
    editor = BLOCK / folder / "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
    commands = set(COMMAND.findall((editor / "🦀️.rs").read_text()))
    sources = [editor / "🦀️.rs", editor / "📋️manifest/🦀️.rs"]
    declared = {row for source in sources if source.is_file() for row in DECLARED.findall(source.read_text())}
    return commands, commands | declared


def main(path):
    apps = {app["id"]: app for app in json.loads(path.read_text())["manifest"]["apps"]}
    failed = False
    for name, folder in EDITORS.items():
        app = apps[f"s.block.{name}@1/*#editor"]
        windows = [action for window in app["windowKinds"] for action in window["actions"]]
        described = {row if isinstance(row, str) else row["id"] for row in app["commands"] + app["actions"] + windows}
        commands, declared = source_ids(folder)
        if not commands:
            raise SystemExit(f"{name}: no command ids found in source; the check cannot decide")
        missing = sorted(declared - described)
        stale = sorted({row["id"] for row in app["commands"]} - declared - STANDARD)
        print(f"{name}: source commands {len(commands)}, declared {len(declared)}, described {len(described)}, missing {missing}, stale {stale}")
        failed = failed or bool(missing or stale)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT))
