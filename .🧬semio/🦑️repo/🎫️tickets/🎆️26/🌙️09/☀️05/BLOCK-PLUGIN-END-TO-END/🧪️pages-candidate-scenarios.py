"""🧪️ Verify that a failed mounted scenario leaves independent release checks runnable."""
from contextlib import redirect_stdout
import io
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from tempfile import TemporaryDirectory
from unittest.mock import patch


ticket = Path(__file__).parent
verifier = runpy.run_path(str(ticket / "🐍️verify-pages-candidate.py"))
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(dir=generated) as work:
    candidate = Path(work) / "site"
    candidate.mkdir()
    (candidate / ".semio-site.json").write_text("{}")
    arguments = [str(candidate), "--scenario", "persistence", "--scenario", "site"]
    output = io.StringIO()

    def mount(command, **options):
        """🎭️ Return a failure for the first browser scenario only."""
        status = 7 if command[6].endswith("pages-persistence.ts") else 0
        if status != 0 and options.get("check"):
            raise subprocess.CalledProcessError(status, command)
        return subprocess.CompletedProcess(command, status)

    with patch.object(sys, "argv", ["verify-pages-candidate.py", *arguments]):
        with patch.object(subprocess, "run", side_effect=mount) as mocked, redirect_stdout(output):
            try:
                verifier["main"]()
            except SystemExit as error:
                assert error.code == 1
            else:
                raise AssertionError("A failed scenario must fail qualification")
    attempts = [Path(call.args[0][6]).name for call in mocked.call_args_list]
    assert attempts == ["🧪️pages-persistence.ts", "🧪️pages-smoke.ts"], attempts
    report = json.loads(output.getvalue().splitlines()[-1])
    assert report["failedScenarios"] == [{"scenario": "persistence", "status": 7}], report

with TemporaryDirectory(dir=generated) as work:
    candidate = Path(work) / "site"
    candidate.mkdir()
    (candidate / ".semio-site.json").write_text("{}")
    puzzle = Path(work) / "puzzle"
    puzzle.mkdir()
    (puzzle / ".semio-artifact.json").write_text('{"owner":"os-dev:puzzle5d:react"}')
    arguments = [str(candidate), "--scenario", "brep-5d-picker", "--puzzle-candidate", str(puzzle)]
    output = io.StringIO()
    with patch.object(sys, "argv", ["verify-pages-candidate.py", *arguments]):
        with patch.object(subprocess, "run", side_effect=mount) as mocked, redirect_stdout(output):
            verifier["main"]()
    smoke = mocked.call_args
    assert smoke.args[0][6].endswith("pages-block5d-brep-picker.ts")
    consumer = smoke.kwargs["env"]["SEMIO_PUZZLE_CATALOG_CONSUMER"]
    assert consumer.startswith("http://127.0.0.1:") and consumer != smoke.args[0][7], consumer
    report = json.loads(output.getvalue().splitlines()[-1])
    assert report["puzzleReceiptSha256"], report

with TemporaryDirectory(dir=generated) as work:
    candidate = Path(work) / "site"
    candidate.mkdir()
    (candidate / ".semio-site.json").write_text("{}")
    puzzle = Path(work) / "puzzle"
    puzzle.mkdir()
    (puzzle / ".semio-artifact.json").write_text('{"owner":"os-dev:puzzle3d:react"}')
    arguments = [str(candidate), "--scenario", "brep-3d-puzzle", "--puzzle3d-candidate", str(puzzle)]
    output = io.StringIO()
    with patch.object(sys, "argv", ["verify-pages-candidate.py", *arguments]):
        with patch.object(subprocess, "run", side_effect=mount) as mocked, redirect_stdout(output):
            verifier["main"]()
    smoke = mocked.call_args
    assert smoke.args[0][6].endswith("pages-brep-roundtrip.ts")
    consumer = smoke.kwargs["env"]["SEMIO_BREP_PUZZLE3D_CONSUMER"]
    assert consumer.startswith("http://127.0.0.1:") and consumer != smoke.args[0][7], consumer
    report = json.loads(output.getvalue().splitlines()[-1])
    assert report["puzzle3dReceiptSha256"], report

with TemporaryDirectory(dir=generated) as work:
    candidate = Path(work) / "site"
    candidate.mkdir()
    (candidate / ".semio-site.json").write_text("{}")
    arguments = [str(candidate), "--scenario", "mesh"]

    def mixed_obj_mount(command, **options):
        """🎯️ Confirm the mounted OBJ companion check has its independent GLB."""
        assert command[6].endswith("mesh-picker-smoke.ts"), command
        fixtures = Path(options["env"]["SEMIO_MESH_PICK_FIXTURES"])
        data = (fixtures / "triangle.glb").read_bytes()
        assert data[:4] == b"glTF" and int.from_bytes(data[4:8], "little") == 2
        assert int.from_bytes(data[8:12], "little") == len(data)
        return subprocess.CompletedProcess(command, 0)

    with patch.object(sys, "argv", ["verify-pages-candidate.py", *arguments]):
        with patch.dict(os.environ, {"SEMIO_MESH_PICK_FORMAT": "obj", "SEMIO_MESH_PICK_VARIANT": "obj-companions"}):
            with patch.object(subprocess, "run", side_effect=mixed_obj_mount) as mocked, redirect_stdout(io.StringIO()):
                verifier["main"]()
    assert mocked.call_count == 1
