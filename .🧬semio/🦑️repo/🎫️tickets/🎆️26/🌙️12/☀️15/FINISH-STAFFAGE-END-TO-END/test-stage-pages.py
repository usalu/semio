"""🧪 Exercise staging, deletion and protection of independent destination files."""

import importlib.util
import json
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("stage_pages", Path(__file__).with_name("stage-pages.py"))
stage = importlib.util.module_from_spec(spec)
spec.loader.exec_module(stage)

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as folder:
    root = Path(folder)
    previous, candidate, destination = [root / name for name in ("previous", "candidate", "destination")]
    for path in (previous, candidate, destination):
        path.mkdir()
    for path, content in ((previous / "old", "old"), (previous / "keep", "before"), (candidate / "keep", "after"), (candidate / "new", "new"), (destination / "old", "old"), (destination / "keep", "before"), (destination / "user", "user")):
        path.write_text(content)
    arguments = ["stage-pages", str(previous), str(candidate), str(destination), "--apply"]
    with patch.object(sys, "argv", arguments):
        stage.main()
    assert {p.name for p in destination.iterdir()} == {"keep", "new", "user"}
    assert (destination / "keep").read_text() == "after"
    assert (destination / "user").read_text() == "user"
    receipt = root / "previous.json"
    receipt.write_text(json.dumps({path.as_posix(): stage.digest(previous / path).hex() for path in stage.files(previous)}))
    retry = [arguments[0], str(receipt), *arguments[2:]]
    (destination / "old").write_text("old")
    with patch.object(sys, "argv", retry), patch.object(stage.shutil, "copy2") as copy:
        stage.main()
    copy.assert_not_called()
    assert not (destination / "old").exists()
    (destination / "keep").write_text("modified")
    with patch.object(sys, "argv", arguments):
        try:
            stage.main()
            raise AssertionError("Expected a conflict")
        except SystemExit as error:
            assert "keep" in str(error)
    assert (destination / "keep").read_text() == "modified"
