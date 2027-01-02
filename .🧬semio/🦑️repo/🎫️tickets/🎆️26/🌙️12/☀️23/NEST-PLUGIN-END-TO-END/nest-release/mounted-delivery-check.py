"""🧾 Check that only a full mount of unchanged Pages bytes creates a delivery witness."""

import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
from unittest.mock import patch

root = Path(__file__).resolve().parents[1]
output = root / "🗑️generated"
source = output / "accept-after-render.py"
script = compile(source.read_text(encoding="utf-8"), str(source), "exec")
real_run_path = runpy.run_path
cut, tree, wasm = (letter * 64 for letter in "abc")
witness = dict(checkoutDigest=cut, sourceTreeDigest=tree, wasmSha256=wasm)

with tempfile.TemporaryDirectory(dir=output) as temp:
    scratch = Path(temp)
    stage = scratch / "site-proof"
    stage.mkdir()
    entry = stage / "index.html"
    (scratch / "model-proof.json").write_text(json.dumps(witness), encoding="utf-8")
    (scratch / "pair-after-proof-model.log").write_text(f"Verified stage {stage}", encoding="utf-8")
    result = scratch / "mounted-proof.json"

    def mount(args, **options):
        if scenario == "failed":
            raise subprocess.CalledProcessError(1, args)
        if scenario == "modified":
            entry.write_text("substitution", encoding="utf-8")
        probes = {arg for arg in args[args.index("--dom-evidence"):] if arg.startswith("--")}
        assert len(probes) == (2 if scenario == "partial" else 29)

    for scenario in ("success", "failed", "modified", "partial"):
        entry.write_text("Nest", encoding="utf-8")
        if scenario == "partial":
            result.unlink(missing_ok=True)
        argv = [str(source), cut, "proof"]
        if scenario == "partial":
            argv += ["--only", "curve-fill-live"]
        with patch.object(sys, "argv", argv), patch.object(subprocess, "run", mount), patch.object(
            runpy, "run_path", side_effect=lambda *args: real_run_path(str(root / "nest-release/deliver.py"))
        ):
            try:
                exec(script, {"__file__": str(scratch / source.name), "__name__": "__main__"})
            except subprocess.CalledProcessError:
                assert scenario == "failed"
            except SystemExit as error:
                assert scenario == "modified" and str(error) == "The staged release changed during mounted verification"
            else:
                assert scenario in ("success", "partial")
        if scenario == "success":
            file_hashes = real_run_path(str(root / "nest-release/deliver.py"))["file_hashes"]
            assert json.loads(result.read_text(encoding="utf-8")) == {**witness, "files": file_hashes(stage)}
        else:
            assert not result.exists()
print("Mounted evidence requires the full diagnostic matrix and the exact accepted bytes")
