"""🧪️ Exercises the actual early release entrypoint with controlled producer receipts."""

from contextlib import redirect_stdout
from hashlib import sha256
from io import StringIO
import json
import os
from pathlib import Path
import runpy
import sys
from tempfile import TemporaryDirectory
from types import SimpleNamespace

ticket = Path(__file__).resolve().parent
verifier = runpy.run_path(str(ticket / "🐍️verify-next-block-release.py"))


def block_descriptor(missing, uncustodied):
    """🧱️ Builds the two editor declarations relevant to the smoke gate."""
    apps = []
    for variant in ("block3d", "block5d"):
        commands = [
            {"id": "openImportMesh", "inPalette": True},
            {"id": "exportPuzzleCatalog", "inPalette": True},
            {"id": "importMesh", "args": [
                {"id": marker, "presentation": {"kind": "hidden"}}
                for marker in ("fileModelSetAsGlb", "fileObjSetAsGlb")
            ]},
            {"id": "exportBrepSource", "inPalette": True, "args": [
                {"id": "retainedByteRangeTransport", "presentation": {"kind": "hidden"},
                 "schema": {"kind": "string"}, "required": False}
            ]},
        ]
        if variant != missing:
            commands.append({"id": "openImportBrep", "inPalette": True, "requiredHostIngress": "original-media"})
        apps.append({"id": f"s.block.{variant}@1/*#editor", "commands": commands})
    custody = [
        {"version": 1, "appId": f"s.block.{variant}@1/*#editor", "windowKindId": f"{variant}-world", "actionId": "openImportBrep"}
        for variant in ("block3d", "block5d") if variant != uncustodied
    ]
    if uncustodied != "board":
        custody.append({"version": 1, "appId": "s.block.block5d@1/*#editor", "windowKindId": "block5d-board", "actionId": "openImportBrep"})
    return {"manifest": {"apps": apps}, "pickerCustodyReceipts": custody}


def check(case):
    """🔬️ Proves missing picker inputs stop execution before a browser is launched."""
    with TemporaryDirectory(prefix="block-early-", dir=ticket / "🗑️generated") as folder:
        workspace = Path(folder)
        source = Path("picker.rs")
        stable = b"original picker"
        (workspace / source).write_bytes(stable if case["source"] else b"changed picker")
        rows = [[source.as_posix(), sha256(stable).hexdigest()]]
        digest = sha256(json.dumps(rows, separators=(",", ":")).encode()).hexdigest()
        receipt = {"schema": "semio.plugin.component-receipt/v1", "pluginId": "block", "packageId": "semio:block",
                   "profile": "release", "target": "wasm32-wasip2", "wasmSha256": "a" * 64, "sourceTreeDigest": digest}
        producer = workspace / ".cache/b/p/m/browser/release/modules/🧱️block/🧾️receipt.json"
        producer.parent.mkdir(parents=True)
        producer.write_text(json.dumps(receipt), encoding="utf-8")
        calls = []

        def stage(content, destination, _):
            assert json.loads(content) == receipt
            module = destination / verifier["BLOCK_MODULE"]
            module.mkdir(parents=True)
            (module / "🔣️.json").write_text(json.dumps(block_descriptor(case["missing"], case.get("uncustodied"))), encoding="utf-8")
            (module / "🧾️sources.json").write_text(json.dumps({"schema": "semio.plugin.component-sources/v1", "rows": rows, "sourceTreeDigest": digest}), encoding="utf-8")
            (destination / ".semio-site.json").write_text("{}", encoding="utf-8")

        def browser(command, env, check):
            assert not check
            scenario = command[command.index("--scenario") + 1]
            calls.append(scenario)
            if scenario == "brep-roundtrip":
                assert [env[name] for name in ("SEMIO_BREP_RAW_OFFLINE", "SEMIO_EXPECT_RAW_BREP_PENDING_PREVIEW",
                                                "SEMIO_BREP_IMPORT_GLB", "SEMIO_BREP_DROP")] == ["1", "1", "", ""]
            if scenario == case.get("mutate"):
                candidate = Path(command[command.index("--scenario") - 1])
                (candidate / ".semio-site.json").write_text('{"other":true}', encoding="utf-8")
            return SimpleNamespace(returncode=int(scenario == case.get("fail")))

        module = runpy.run_path(str(ticket / "🐍️build-current-block-candidate.py"))["main"]
        module.__globals__.update(
            __file__=str(workspace / "driver.py"),
            runpy=SimpleNamespace(run_path=lambda _: {
                **verifier, "verify_signed_protocol": lambda *_: {}, "wait_for_builds": lambda *_: None,
                "stage_block_browser": stage, "verify_guest": lambda *_: None, "BLOCK_RELEASE_INPUTS": (source,),
            }),
            subprocess=SimpleNamespace(run=browser),
        )
        args, original_directory = sys.argv, Path.cwd()
        attempts = case.get("attempts", 1)
        output = StringIO()
        try:
            sys.argv = ["driver.py", "--existing-guest", *(["--smoke"] if case["smoke"] else [])]
            os.chdir(workspace)
            with redirect_stdout(output):
                for _ in range(attempts):
                    try:
                        module()
                    except (ValueError, RuntimeError) as error:
                        assert case["failure"] in str(error), (case["name"], str(error))
                    else:
                        assert "failure" not in case, case["name"]
        finally:
            os.chdir(original_directory)
            sys.argv = args
        receipts = [json.loads(line) for line in output.getvalue().splitlines() if line.startswith('{"site":')]
        sites = {Path(row["site"]) for row in receipts}
        assert len(sites) == (0 if "failure" in case else attempts), case["name"]
        assert set((workspace / "🗑️generated").iterdir()) == sites, case["name"]
        for row in receipts:
            proof = Path(row["site"]) / ".semio-site.json"
            assert sha256(proof.read_bytes()).hexdigest() == row["siteReceipt"]
        assert len(calls) == case["browserCalls"], (case["name"], calls)
        print(case["name"], flush=True)


for case in json.loads((ticket / "release-block-early-gates.json").read_bytes()):
    check(case)
