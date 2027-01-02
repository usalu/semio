from importlib.util import module_from_spec, spec_from_file_location
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

TICKET = Path(__file__).resolve().parent
SPEC = spec_from_file_location("inventory", TICKET / "verify-pages-inventory-dec28.py")
inventory = module_from_spec(SPEC)
SPEC.loader.exec_module(inventory)
LAW = json.loads((TICKET / "draw-native-generation.json").read_bytes())
PRODUCER = {"id": "20270101T103925219Z-15475-hldray", "command": "repo capacity run --memory=1280 -- repo ./📜️script.ts dev browser-describe draw"}
OWNER = "🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser"

def row(path, name):
    raw = (path / name).read_bytes()
    return {"path": name, "bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}

class NativeProducer(unittest.TestCase):
    def test_managed_run_and_complete_generation(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        for case in LAW["cases"]:
            with self.subTest(case=case["name"]), TemporaryDirectory(dir=generated) as scratch:
                workspace = Path(scratch)
                module = workspace / "module"
                module.mkdir()
                for name, value in LAW["files"].items():
                    (module / name).write_text(value)
                (module / ".semio-artifact.json").write_text(json.dumps({"version": 1, "owner": OWNER, "files": sorted(LAW["files"])}))
                files = sorted([*LAW["files"], ".semio-artifact.json"])
                artifact = {"version": 1, "path": str(module), "owner": OWNER, "files": [row(module, name) for name in files]}
                run = {"version": 1, **PRODUCER, "state": "finished", "exitCode": 0}
                change = case["change"]
                if change == "directory": artifact["path"] = str(workspace / "other")
                elif change == "owner": artifact["owner"] = "other"
                elif change == "command": run["command"] = "repo other"
                elif change == "failed": run["exitCode"] = 1
                elif change in ("descriptor", "core", "roster", "receipt", "extra"):
                    name = {"descriptor": "🔣️.json", "core": "draw.core.wasm", "roster": "🧾️sources.json", "receipt": "🧾️receipt.json", "extra": "extra"}[change]
                    (module / name).write_text("changed")
                elif change == "omitted": (module / "🧾️sources.json").unlink()
                location = workspace / ".cache/f/runs" / PRODUCER["id"]
                location.mkdir(parents=True)
                (location / "run.json").write_text(json.dumps(run))
                record = json.dumps({"browserArtifact": artifact}) + "\n"
                (location / "output.log").write_text(record * {"missing": 0, "duplicate": 2}.get(change, 1))
                if case["valid"]:
                    self.assertEqual(list(inventory.verify_native_producer(workspace, module, PRODUCER)), files)
                else:
                    with self.assertRaises(ValueError): inventory.verify_native_producer(workspace, module, PRODUCER)

    def test_packaged_unchanged_files_bind_native_inventory(self):
        prefix = "🔌️plugin-modules/🖍️draw/"
        issued = {"🔣️.json": {"bytes": 1, "sha256": "a" * 64}}
        paths = {prefix + "🔣️.json": {"bytes": 1, "sha256": "a" * 64}}
        inventory.verify_native_packaged_files(paths, issued, "draw")
        paths[prefix + "🔣️.json"]["sha256"] = "b" * 64
        with self.assertRaises(ValueError):
            inventory.verify_native_packaged_files(paths, issued, "draw")

    def test_installed_preflight_uses_release_gate(self):
        from unittest.mock import patch
        spec = spec_from_file_location("acceptance", TICKET / "run-pinned-pages-acceptance-dec30.py")
        acceptance = module_from_spec(spec)
        spec.loader.exec_module(acceptance)
        with patch.object(acceptance.subprocess, "run") as run:
            acceptance.verified_candidate(Path("site"), Path("workspace"), installed=True)
            command = run.call_args.args[0]
            self.assertIn("--release", command)
            self.assertIn("--installed", command)
            self.assertTrue(run.call_args.kwargs["check"])

if __name__ == "__main__": unittest.main()
