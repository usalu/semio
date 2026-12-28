"""🧭 Check the terrain editor's required command edges before capturing release sources."""
import json
from pathlib import Path
import sys
import tomllib


def check(root):
    fixture = json.loads(Path(__file__).with_suffix(".json").read_bytes())
    editor = root / fixture["editor"]
    manifest = tomllib.loads(editor.read_text(encoding="utf-8"))
    commands = set(fixture["commands"])
    missing = commands - manifest["dependencies"].keys()
    assert not missing, f"{editor} lacks terrain command dependencies: {sorted(missing)}"
    for command in commands:
        target = (editor.parent / manifest["dependencies"][command]["path"]).resolve() / "Cargo.toml"
        dependency = tomllib.loads(target.read_text(encoding="utf-8"))
        assert dependency["package"]["name"] == command, f"{target} does not declare {command}"
    for path in fixture["locks"]:
        lock = tomllib.loads((root / path).read_text(encoding="utf-8"))
        packages = {row["name"]: row for row in lock["package"]}
        assert commands.issubset(packages), f"{path} lacks terrain command packages"
        editor_package = packages[manifest["package"]["name"]]
        assert commands.issubset(editor_package["dependencies"]), f"{path} lacks terrain editor command edges"


if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve())
    print("Both terrain commands are declared and locked in Hub and terrain")
