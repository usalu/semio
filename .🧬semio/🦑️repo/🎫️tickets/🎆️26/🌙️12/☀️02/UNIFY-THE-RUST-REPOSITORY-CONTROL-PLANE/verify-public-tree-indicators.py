"""🧪 Compare real public folder metadata with an independent filesystem oracle."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
workspace = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
fixture = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🗂️codebase/🧪️tests/🧫️fixtures/path-inventory.json"
cases = json.loads(fixture.read_text())["folderIndicators"]
subjects = [Path(arg).resolve() for arg in sys.argv[1:]]

def nodes(node):
    yield node
    for child in node.get("Children") or []:
        yield from nodes(child)

def kinds(folder):
    markers = ("package.json", "pyproject.toml", "go.mod", "Cargo.toml")
    required = any((folder / marker).exists() for marker in markers)
    required |= any(path.name.endswith((".csproj", ".sln")) and not path.is_dir() for path in folder.iterdir())
    return "required" if required else "organization"

with tempfile.TemporaryDirectory(prefix="tm-", dir=generated) as private:
    root = Path(private)
    (root / ".🧬semio/🦑️repo").mkdir(parents=True)
    (root / "package.json").write_text('{"workspaces":[]}')
    (root / "📋️project.json").write_text("{}")
    expected = {}
    for case in cases:
        if "link" in case and os.name != "posix":
            continue
        folder = root / "cases" / case["name"]
        folder.mkdir(parents=True)
        (folder / "item.rs").touch()
        if name := case.get("file"):
            (folder / name).touch()
        if name := case.get("directory"):
            (folder / name).mkdir()
        if name := case.get("link"):
            target = case.get("target", "missing")
            if "target" in case:
                (folder / target).mkdir()
            (folder / name).symlink_to(target, target_is_directory="target" in case)
        expected[folder.relative_to(root).as_posix()] = kinds(folder)
    outputs = []
    for binary in subjects:
        run = subprocess.run([binary, "--repo", root, "--lang=en", "--json", "tree", "monorepo", "--scope", "cases"],
                             cwd=root, capture_output=True, timeout=30, check=True)
        actual = {node["Data"]["path"]: node["Data"]["kind"] for node in nodes(json.loads(run.stdout)) if node["Kind"] == "folder"}
        assert actual == expected, (actual, expected)
        outputs.append(run.stdout)
    assert len(set(outputs)) == 1, "folder or child identity output changed"
    print(json.dumps({"fixtures": expected, "subjects": len(subjects)}, ensure_ascii=False))
