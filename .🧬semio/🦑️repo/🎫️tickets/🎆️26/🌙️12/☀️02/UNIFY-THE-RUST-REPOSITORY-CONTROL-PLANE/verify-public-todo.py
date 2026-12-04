"""📝 Check that public TODO command results address the same items through subsequent commands."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

binary, artifacts = map(Path, sys.argv[1:])
with tempfile.TemporaryDirectory(dir=artifacts, prefix="td-") as private:
    root = Path(private)
    folder = root / "app"
    folder.mkdir()
    document = folder / ".todos.md"
    document.write_text("- TODO Bare Task\n", encoding="utf-8")
    def run(*args):
        process = subprocess.run([binary, "--repo", root, "--json", "todo", *args], capture_output=True, text=True, timeout=30)
        assert process.returncode == 0, (args, process.returncode, process.stdout, process.stderr)
        return json.loads(process.stdout)
    item, = run("list")["todos"]
    changed = run("change", item["id"], "--name", "Renamed Task")["todoChange"]
    assert changed["name"] == "Renamed Task" and document.read_text() == "- TODO Renamed Task: \n"
    assert run("delete", changed["id"])["todoDelete"] and document.read_text() == ""
    document.write_text("- TODO Keep Me", encoding="utf-8")
    created = run("create", "app", "Persisted Again", "record")["todoCreate"]
    assert run("search", "Persisted")["todos"] == [created]
    assert run("delete", created["id"])["todoDelete"] and [row["name"] for row in run("list")["todos"]] == ["Keep Me"]
print("Public list, change, delete, create, search and returned-ID round trips passed")
