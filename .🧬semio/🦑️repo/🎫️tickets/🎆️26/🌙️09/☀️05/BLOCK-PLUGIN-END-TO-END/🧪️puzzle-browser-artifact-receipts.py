"""🧪 Check that a mounted Puzzle consumer receipt covers its complete browser artifact."""

import gzip
from hashlib import sha256
import json
from pathlib import Path
import runpy
import subprocess
import sys
from unittest.mock import Mock, patch
from tempfile import TemporaryDirectory
import unittest

TICKET = Path(__file__).parent
verification = runpy.run_path(str(TICKET / "🐍️verify-next-block-release.py"))
verifier = verification["verify_puzzle_receipts"]


def attach_log(process, stream):
    process.stdout = stream
    return process


class ArtifactReceiptTests(unittest.TestCase):
    def setUp(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        temporary = TemporaryDirectory(prefix="puzz-", dir=generated)
        self.addCleanup(temporary.cleanup)
        self.parent = Path(temporary.name)
        self.root = self.parent / "puzzle"
        self.root.mkdir()
        self.candidates = {"puzzle3d": self.root}
        self.guest = json.dumps({
            "schema": "semio.plugin.component-receipt/v1", "pluginId": "puzzle", "packageId": "semio:puzzle",
            "profile": "release", "target": "wasm32-wasip2", "wasmSha256": "a" * 64, "sourceTreeDigest": "b" * 64,
        }).encode()
        self.guest_name = "🔌️plugin-modules/🧩️puzzle/🧾️receipt.json"
        guest = self.root / self.guest_name
        guest.parent.mkdir(parents=True)
        guest.write_bytes(self.guest)
        self.entry = self.root / "index.html"
        self.entry.write_bytes(b"old")
        self.raw = self.root / ".semio-artifact.json"

    def raw_files(self, *files):
        self.raw.write_text(json.dumps({"version": 1, "owner": "os-dev:puzzle3d:react", "files": [self.guest_name, *files]}))

    def test_current_puzzle_source_cut_is_required_on_promotion(self):
        fixture = json.loads((TICKET / "🧪️release-source-cut.json").read_bytes())
        workspace = self.parent / "workspace"
        paths = []
        for name, text in fixture["files"]:
            source = workspace / name
            source.parent.mkdir(parents=True, exist_ok=True)
            source.write_bytes(text.encode())
            paths.append(Path(name))
        receipt = json.loads(self.guest)
        digest = fixture["sourceTreeDigest"]
        receipt["sourceTreeDigest"] = digest
        guest = json.dumps(receipt).encode()
        receipt_path = self.root / self.guest_name
        receipt_path.write_bytes(guest)
        source_path = receipt_path.with_name("🧾️sources.json")
        source_path.write_text(json.dumps({
            "schema": "semio.plugin.component-sources/v1", "sourceTreeDigest": digest, "rows": fixture["rows"],
        }, ensure_ascii=False), encoding="utf-8")
        self.raw_files("index.html", source_path.relative_to(self.root).as_posix())
        with patch.dict(verifier.__globals__, {"PUZZLE_HANDOFF_INPUTS": {"puzzle3d": tuple(paths)}}):
            self.assertIn("puzzle3d", verifier(self.candidates, guest, source_workspace=workspace))
            (workspace / paths[0]).write_bytes(b"new Puzzle implementation")
            self.assertIn("puzzle3d", verifier(self.candidates, guest))
            with self.assertRaisesRegex(ValueError, "changed since the guest build"):
                verifier(self.candidates, guest, source_workspace=workspace)

    def test_descriptor_declares_exact_companion_picker_for_both_editors(self):
        fixture = json.loads((TICKET / "🧪️block-companion-descriptor.json").read_bytes())
        descriptor = self.root / verification["BLOCK_MODULE"] / "🔣️.json"
        descriptor.parent.mkdir(parents=True)
        for law in fixture["cases"]:
            with self.subTest(law=law["name"]):
                apps = []
                for variant in ("block3d", "block5d"):
                    markers = []
                    for marker in fixture["markers"]:
                        mode = law.get("mode") if variant == law.get("variant") and marker == law.get("marker") else None
                        if mode != "missing":
                            markers.append({"id": marker, "presentation": {"kind": "visible" if mode == "visible" else "hidden"}})
                        if mode == "duplicate":
                            markers.append(markers[-1])
                    commands = [{"id": name, "inPalette": True} for name in ("openImportMesh", "exportPuzzleCatalog")]
                    commands.extend([
                        {"id": "openImportBrep", "inPalette": True, "requiredHostIngress": "original-media"},
                        {"id": "exportBrepSource", "inPalette": True, "args": [{
                            "id": "retainedByteRangeTransport", "presentation": {"kind": "hidden"},
                            "schema": {"kind": "string"}, "required": False,
                        }]},
                        {"id": "importMesh", "inPalette": False, "args": markers},
                    ])
                    apps.append({"id": f"s.block.{variant}@1/*#editor", "commands": commands})
                custody = [
                    {"version": 1, "appId": f"s.block.{variant}@1/*#editor", "windowKindId": f"{variant}-{window}", "actionId": "openImportBrep"}
                    for variant, window in (("block3d", "world"), ("block5d", "board"), ("block5d", "world"))
                ]
                descriptor.write_text(json.dumps({"manifest": {"apps": apps}, "pickerCustodyReceipts": custody}))
                verify = verification["verify_exchange_descriptor"]
                if law.get("mode"):
                    with self.assertRaisesRegex(ValueError, f"{law['variant']}.*{law['marker']}"):
                        verify(self.root, require_raw_picker=True)
                else:
                    verify(self.root, require_raw_picker=True)

    def test_equal_guest_and_file_names_do_not_hide_changed_browser_bytes(self):
        self.raw_files("index.html")
        original = verifier(self.candidates, self.guest)
        self.assertIn("puzzle3d", original)
        self.entry.write_bytes(b"new")
        self.assertNotEqual(verifier(self.candidates, self.guest), original)

    def test_relative_parent_and_duplicate_file_are_refused(self):
        outside = self.parent / "other.html"
        outside.write_bytes(b"outside")
        for paths in (["../other.html"], ["index.html", "index.html"]):
            self.raw_files(*paths)
            with self.assertRaises(ValueError):
                verifier(self.candidates, self.guest)

    def generation(self, variant, path):
        return {"version": 1, "path": str(path.resolve()), "owner": f"os-dev:{variant}:react", "files": [
            {"path": name, "bytes": len(data), "sha256": sha256(data).hexdigest()}
            for name, data in ((self.guest_name, self.guest), ("index.html", b"old"),
                               (".semio-artifact.json", self.raw.read_bytes()))
        ]}

    def test_run_generation_detects_changed_bytes_and_a_missing_file_claim(self):
        self.raw_files("index.html")
        claims = {"puzzle3d": self.generation("puzzle3d", self.root)}
        self.assertIn("puzzle3d", verifier(self.candidates, self.guest, claims))
        self.entry.write_bytes(b"new")
        with self.assertRaises(ValueError):
            verifier(self.candidates, self.guest, claims)
        self.entry.write_bytes(b"old")
        claims["puzzle3d"]["files"].pop()
        with self.assertRaises(ValueError):
            verifier(self.candidates, self.guest, claims)

    def test_managed_run_must_name_each_exact_consumer_once(self):
        second = self.parent / "puzzle5d"
        second.mkdir()
        log = self.parent / "run.log"
        self.raw_files("index.html")
        two = self.generation("puzzle2d", self.root)
        three = self.generation("puzzle3d", self.root)
        five = self.generation("puzzle5d", second)
        def verify_log(*claims):
            log.write_text("Compiler ready\n" + "\n".join(json.dumps({"browserArtifact": claim}) for claim in claims))
            return verification["read_browser_builds"](log, self.parent, requested=("puzzle2d", "puzzle3d", "puzzle5d"))
        self.assertEqual(verify_log(two, three, five), {"puzzle2d": two, "puzzle3d": three, "puzzle5d": five})
        for claims in ((three, five), (two, three, three, five), (two, three, {**five, "path": str(self.parent.parent)})):
            with self.assertRaises(ValueError):
                verify_log(*claims)

    def test_archived_managed_log_keeps_the_exact_puzzle_generations(self):
        self.raw_files("index.html")
        log = self.parent / "output.log"
        archived = log.with_name("output.log.gz")
        variants = ("puzzle2d", "puzzle3d", "puzzle5d")
        generations = {variant: self.generation(variant, self.root) for variant in variants}
        with gzip.open(archived, "wt", encoding="utf-8") as stream:
            for receipt in generations.values():
                stream.write(json.dumps({"browserArtifact": receipt}) + "\n")
        read = verification["read_browser_builds"]
        self.assertEqual(read(log, self.parent, requested=variants), generations)
        self.assertEqual(read(archived, self.parent, requested=variants), generations)

    def test_block_stages_the_reported_generation_and_refuses_changed_browser_bytes(self):
        component_receipt = verification["BLOCK_MODULE"] / "🧾️receipt.json"
        linked = self.root / component_receipt
        linked.parent.mkdir(parents=True)
        linked.write_bytes(b"exact Block guest")
        asset = self.root / "assets" / "entry.js"
        asset.parent.mkdir()
        asset.write_bytes(b"export const block = true;")
        recipe = json.loads(verification["BLOCK_BROWSER_CONTRACT"].read_bytes())
        witness_name = verification["BLOCK_BROWSER_WITNESS"]
        asset_name = asset.relative_to(self.root).as_posix()
        def claimed(name, data):
            return {"path": name, "bytes": len(data), "sha256": sha256(data).hexdigest()}
        (self.root / witness_name).write_text(json.dumps({
            "version": 2, "owner": recipe["owner"],
            "inputs": [claimed(name, Path(name).read_bytes()) for name in recipe["inputs"]],
            "outputs": [claimed(asset_name, asset.read_bytes())], "startup": [asset_name],
        }), encoding="utf-8")
        names = [component_receipt.as_posix(), "index.html", asset_name, witness_name]
        self.raw.write_text(json.dumps({"version": 1, "owner": "os-dev:block2d:react", "files": names}))
        files = []
        for name in [*names, ".semio-artifact.json"]:
            data = (self.root / name).read_bytes()
            files.append({"path": name, "bytes": len(data), "sha256": sha256(data).hexdigest()})
        generation = {"version": 1, "owner": "os-dev:block2d:react", "path": str(self.root.resolve()), "files": files}
        stage = verification["stage_block_browser"]
        read = verification["read_browser_builds"]
        destination = self.parent / "staged"
        def publish(command, **_):
            copied = Path(command[command.index("--build") + 1])
            self.assertNotEqual(copied, self.root)
            self.assertEqual((copied / component_receipt).read_bytes(), b"exact Block guest")
            self.assertEqual((copied / "index.html").read_bytes(), b"old")
            self.assertEqual(command[command.index("--destination") + 1], str(destination))
        for changed in (False, True):
            with self.subTest(changed=changed):
                def finish():
                    if changed:
                        self.entry.write_bytes(b"new")
                    return 0
                replacements = {"read_browser_builds": lambda log, **kwargs: read(log, self.parent, **kwargs)}
                with patch.dict(stage.__globals__, replacements), patch("subprocess.Popen") as process, patch("subprocess.run", side_effect=publish) as installer:
                    runner = process.return_value.__enter__.return_value
                    runner.stdout = iter([json.dumps({"browserArtifact": generation}) + "\n"])
                    runner.wait.side_effect = finish
                    if changed:
                        with self.assertRaisesRegex(ValueError, "differs from its producer generation"):
                            stage(b"exact Block guest", destination, {})
                        installer.assert_not_called()
                    else:
                        stage(b"exact Block guest", destination, {})
                        installer.assert_called_once()

    def test_strict_gate_stages_puzzle_before_waiting_for_block_and_2d(self):
        qualify = runpy.run_path(str(TICKET / "🐍️qualify-current-block-candidate.py"))["main"]
        stage, puzzle, smoke = (self.parent / name / "run.json" for name in ("block", "puzzle", "smoke"))
        block = stage.parent
        block.mkdir()
        (self.parent / ".semio-site.json").write_bytes(b"installed")
        (block / ".semio-site.json").write_bytes(b"fixture")
        component = block / verification["BLOCK_MODULE"] / "🧾️receipt.json"
        component.parent.mkdir(parents=True)
        component.write_bytes(b"component receipt fixture")
        stage.with_name("output.log").write_text(json.dumps({
            "site": str(block), "siteReceipt": sha256(b"fixture").hexdigest(), "guestWasm": "expected",
        }))
        events = []
        def wait(runs, _timeout):
            if stage in runs:
                events.append("wait-block")
            elif smoke in runs:
                events.append("wait-smoke")
                raise InterruptedError("stop before witness or promotion")
            else:
                self.assertEqual(runs, [puzzle])
                events.append("wait-puzzle")
        def copy(_generation, directory, _component_receipt):
            events.append("copy-puzzle")
            return {variant: directory / variant for variant in ("puzzle3d", "puzzle5d")}
        verifier = {
            "wait_for_builds": wait, "verify_signed_protocol": lambda *_: {},
            "read_browser_builds": lambda _log, **_kwargs: {}, "snapshot_browser_builds": copy,
            "BLOCK_MODULE": verification["BLOCK_MODULE"], "PUZZLE_MODULE": verification["PUZZLE_MODULE"], "read_guest_receipt": lambda _bytes: {"wasmSha256": "expected"},
        }
        artifacts = {"run_receipt": lambda name: self.parent / name / "run.json"}
        arguments = [
            "verify", "--stage-run", "block", "--puzzle-run", "puzzle", "--puzzle2d-smoke-run", "smoke",
            "--carriers-run", "carriers", "--open-face-run", "open", "--promote-to", str(self.parent),
        ]
        with patch.object(sys, "argv", arguments), patch.object(runpy, "run_path", side_effect=[verifier, artifacts]):
            with self.assertRaises(InterruptedError):
                qualify()
        self.assertEqual(events, ["wait-puzzle", "copy-puzzle", "wait-block", "wait-smoke"])

    def test_explicit_2d_build_uses_only_the_2d_generation(self):
        self.raw_files("index.html")
        log = self.parent / "run.log"
        three = self.generation("puzzle3d", self.root)
        two = self.generation("puzzle2d", self.root)
        log.write_text(json.dumps({"browserArtifact": two}))
        self.assertEqual(verification["read_browser_builds"](log, self.parent, requested=("puzzle2d",)), {"puzzle2d": two})
        log.write_text(json.dumps({"browserArtifact": three}))
        with self.assertRaises(ValueError):
            verification["read_browser_builds"](log, self.parent, requested=("puzzle2d",))

    def test_2d_generation_pins_guest_and_all_browser_bytes(self):
        self.raw.write_text(json.dumps({"version": 1, "owner": "os-dev:puzzle2d:react", "files": [self.guest_name, "index.html"]}))
        candidates = {"puzzle2d": self.root}
        generation = {"puzzle2d": self.generation("puzzle2d", self.root)}
        before = verifier(candidates, self.guest, generation)
        self.assertIn("puzzle2d", before)
        self.entry.write_bytes(b"new")
        with self.assertRaises(ValueError):
            verifier(candidates, self.guest, generation)
        self.assertNotEqual(before, verifier(candidates, self.guest))

    def test_promotion_passes_all_handoff_digests_to_release_gate(self):
        handoff = runpy.run_path(str(TICKET / "🐍️verify-release-puzzle-handoffs.py"))
        promote = handoff["promote_after_handoff"]
        block, destination = self.parent / "block", self.parent / "destination"
        block.mkdir()
        destination.mkdir()
        for folder in (block, destination):
            (folder / ".semio-site.json").write_bytes(b"site")
            guest = folder / verification["BLOCK_MODULE"] / "🧾️receipt.json"
            guest.parent.mkdir(parents=True)
            guest.write_bytes(b"block")
        fixture = json.loads((TICKET / "🧪️release-source-cut.json").read_bytes())
        workspace = self.parent / "workspace"
        required = tuple(Path(name) for name, _ in fixture["files"])
        for name, value in fixture["files"]:
            source = workspace / name
            source.parent.mkdir(parents=True, exist_ok=True)
            source.write_bytes(value.encode())
        guest_data = json.loads(self.guest)
        guest_data["sourceTreeDigest"] = fixture["sourceTreeDigest"]
        puzzle_guest = json.dumps(guest_data).encode()
        provenance = json.dumps({"schema": "semio.plugin.component-sources/v1", "sourceTreeDigest": fixture["sourceTreeDigest"], "rows": fixture["rows"]}, ensure_ascii=False).encode()
        products = self.parent / "products"
        receipt = products / "browser/release/modules/🧩️puzzle/🧾️receipt.json"
        receipt.parent.mkdir(parents=True)
        receipt.write_bytes(puzzle_guest)
        candidates = {}
        for variant in ("puzzle2d", "puzzle3d", "puzzle5d"):
            root = self.parent / variant
            root.mkdir()
            guest = root / self.guest_name
            guest.parent.mkdir(parents=True)
            guest.write_bytes(puzzle_guest)
            sources = guest.with_name("🧾️sources.json")
            sources.write_bytes(provenance)
            (root / ".semio-artifact.json").write_text(json.dumps({"version": 1, "owner": f"os-dev:{variant}:react", "files": [self.guest_name, sources.relative_to(root).as_posix()]}))
            candidates[variant] = root
        digests = verifier(candidates, puzzle_guest)
        claims = {variant: {"path": str(root), "digest": digests[variant]} for variant, root in candidates.items()}
        frame = {"block": str(block), "blockReceiptSha256": sha256(b"site").hexdigest(), "puzzleReleaseWasm": "a" * 64, "puzzleConsumers": claims}
        release = {**verification, "wait_for_builds": lambda *_: None, "verify_signed_protocol": lambda *_: b"signed protocol", "read_guest_receipt": lambda _: {"wasmSha256": "b" * 64}}
        replacements = {"release_verifier": release, "products": products, "release_result": lambda *_: frame,
                        "staged_block_candidate": lambda _: block, "run_receipt": lambda _: self.parent / "run.json", "CARRIERS": ()}
        with patch.object(Path, "cwd", return_value=workspace), patch.dict(verifier.__globals__, {"PUZZLE_HANDOFF_INPUTS": {variant: required for variant in candidates}}), \
             patch.dict(promote.__globals__, replacements), patch("subprocess.run") as run:
            promote("block-run", "handoff-run", destination, {})
            command = run.call_args.args[0]
            self.assertEqual(command[command.index("--puzzle2d-candidate") + 1], str(candidates["puzzle2d"]))
            self.assertEqual(json.loads(command[command.index("--puzzle-browser-digests") + 1]), digests)
            self.assertEqual(command[command.index("--expected-destination-receipt") + 1], sha256(b"site").hexdigest())
            self.assertNotIn("--previous-guest-sha", command)
            (workspace / required[0]).write_bytes(b"source changed after handoff")
            run.reset_mock()
            with self.assertRaisesRegex(ValueError, "changed since the guest build"):
                promote("block-run", "handoff-run", destination, {})
            run.assert_not_called()
            self.assertEqual((destination / ".semio-site.json").read_bytes(), b"site")

    def test_release_gate_schedules_the_pinned_2d_consumer(self):
        main = verification["main"]
        block = self.parent / "block"
        block.mkdir()
        (block / ".semio-site.json").write_bytes(b"site")
        component = self.parent / "block-receipt"
        component.write_bytes(b"block")
        receipt = self.parent / "puzzle-receipt"
        receipt.write_bytes(self.guest)
        calls = []
        def run(command, **_):
            calls.append(command)
            return type("Result", (), {"returncode": 0})()
        arguments = ["verify", "--component-receipt", str(component), "--staged", str(block), "--puzzle2d-candidate", str(self.root)]
        replacements = {"PUZZLE_RELEASE_RECEIPT": receipt, "read_guest_receipt": lambda _: {"wasmSha256": "a" * 64},
                        "verify_guest": lambda *_: {}, "verify_exchange_descriptor": lambda *_args, **_kwargs: None,
                        "verify_puzzle_receipts": lambda *_, **_options: {"puzzle2d": "digest"}}
        with patch.object(sys, "argv", arguments), patch.dict(main.__globals__, replacements), patch("subprocess.run", side_effect=run):
            main()
        mounted, = (command for command in calls if "block2d-puzzle2d" in command)
        self.assertEqual(mounted[mounted.index("--puzzle2d-candidate") + 1], str(self.root))

    def test_promotion_refuses_failed_puzzle_check_and_changed_destination(self):
        main = verification["main"]
        block, destination = self.parent / "block", self.parent / "destination"
        block.mkdir()
        destination.mkdir()
        (block / ".semio-site.json").write_bytes(b"candidate")
        installed = destination / ".semio-site.json"
        installed.write_bytes(b"current")
        component = self.parent / "block-receipt"
        component.write_bytes(b"block")
        receipt = self.parent / "puzzle-receipt"
        receipt.write_bytes(self.guest)
        calls = []
        def run(command, **_):
            calls.append(command)
            return type("Result", (), {"returncode": 7 if "block2d-puzzle2d" in command else 0})()
        arguments = [
            "verify", "--component-receipt", str(component), "--staged", str(block), "--promote-to", str(destination),
            "--puzzle2d-candidate", str(self.root), "--puzzle3d-candidate", str(self.root), "--puzzle-candidate", str(self.root),
        ]
        for option in ("--brep-through-hole-carrier", "--brep-periodic-carrier", "--brep-sphere-carrier", "--brep-open-face-carrier"):
            arguments.extend((option, str(component)))
        replacements = {"PUZZLE_RELEASE_RECEIPT": receipt, "read_guest_receipt": lambda _: {"wasmSha256": "a" * 64, "sourceTreeDigest": "b" * 64},
                        "verify_guest": lambda *_: {}, "verify_guest_source_cut": Mock(),
                        "verify_exchange_descriptor": Mock(), "verify_block_browser_source_cut": Mock(),
                        "verify_puzzle_receipts": lambda *_, **_options: {variant: "digest" for variant in ("puzzle2d", "puzzle3d", "puzzle5d")}}
        with patch.object(sys, "argv", [*arguments, "--expected-destination-receipt", sha256(b"other").hexdigest()]), patch.dict(main.__globals__, replacements), patch("subprocess.run", side_effect=run):
            with self.assertRaisesRegex(RuntimeError, "before browser verification"):
                main()
            self.assertEqual(calls, [])
        with patch.object(sys, "argv", [*arguments, "--expected-destination-receipt", sha256(b"current").hexdigest()]), patch.dict(main.__globals__, replacements), patch("subprocess.run", side_effect=run):
            with self.assertRaises(SystemExit) as failed:
                main()
            self.assertEqual(failed.exception.code, 1)
        self.assertTrue(any("block2d-puzzle2d" in command for command in calls))
        self.assertFalse(any("promote" in command or "--memory=1536" in command for command in calls))
        self.assertEqual(installed.read_bytes(), b"current")

    def test_release_waits_for_disk_and_retries_only_pre_work_capacity_refusal(self):
        supervisor = runpy.run_path(str(TICKET / "🐍️await-funded-block-release.py"))
        wait = supervisor["wait_for_capacity"]
        states = [
            {"sampleFresh": True, "headroomMegabytes": 2048, "disk": {"level": "hard"}},
            {"sampleFresh": True, "headroomMegabytes": 1024, "disk": {"level": "soft"}},
            {"sampleFresh": False, "headroomMegabytes": 2048, "disk": {"level": "soft"}},
            {"sampleFresh": True, "headroomMegabytes": 2048, "disk": {"level": "soft"}},
        ]
        samples = [type("Result", (), {"stdout": json.dumps(state)})() for state in states]
        with patch("subprocess.run", side_effect=samples) as status, patch.dict(wait.__globals__, {"sleep": lambda _: None}):
            wait({})
        self.assertEqual(status.call_count, len(states))

        managed = supervisor["managed_run"]
        success = "Run 20261230T010000000Z-10-abcdef: output and log\n"
        for started in (False, True):
            with self.subTest(started=started):
                with patch("subprocess.Popen") as popen, patch.dict(managed.__globals__, {"wait_for_capacity": lambda _: None, "sleep": lambda _: None}):
                    process = popen.return_value.__enter__.return_value
                    denied = ["Capacity execution failed / Kapazitätsausführung fehlgeschlagen\n"]
                    if started:
                        denied.insert(0, supervisor["MAKE_BLOCK"] + "\n")
                    process.stdout = iter(denied)
                    process.wait.side_effect = [2] if started else [2, 0]
                    if started:
                        with self.assertRaises(subprocess.CalledProcessError):
                            managed(["repo", "fixture"], {}, supervisor["MAKE_BLOCK"])
                        self.assertEqual(popen.call_count, 1)
                    else:
                        def attempts():
                            yield iter(denied)
                            yield iter([success])
                        logs = attempts()
                        popen.return_value.__enter__.side_effect = lambda: attach_log(process, next(logs))
                        self.assertEqual(managed(["repo", "fixture"], {}, supervisor["MAKE_BLOCK"]), "20261230T010000000Z-10-abcdef")
                        self.assertEqual(popen.call_count, 2)

    def test_release_supervisor_threads_the_exact_run_ids_and_baseline(self):
        supervisor = runpy.run_path(str(TICKET / "🐍️await-funded-block-release.py"))
        destination = self.parent / "pages"
        destination.mkdir()
        (destination / ".semio-site.json").write_bytes(b"baseline")
        launch = supervisor["main"]
        with patch.object(sys, "argv", ["supervisor", "--promote-to", str(destination)]), patch.dict(launch.__globals__) as owners:
            managed = Mock(side_effect=["block-run", "puzzle-run", "pages-run"])
            owners["managed_run"] = managed
            launch()
        block, puzzle, pages = (call.args[0] for call in managed.call_args_list)
        self.assertIn("--smoke", block)
        self.assertEqual(puzzle[puzzle.index("--block-run") + 1], "block-run")
        self.assertEqual(pages[pages.index("--promote-after-handoff-run") + 1], "puzzle-run")
        self.assertEqual(pages[pages.index("--expected-destination-receipt") + 1], sha256(b"baseline").hexdigest())

    def test_snapshot_retains_the_exact_product_during_a_later_publication(self):
        self.raw_files("index.html")
        claims = {"puzzle3d": self.generation("puzzle3d", self.root)}
        candidates = verification["snapshot_browser_builds"](claims, self.parent / "sealed", verification["PUZZLE_MODULE"] / "🧾️receipt.json")
        self.entry.write_bytes(b"new")
        self.assertIn("puzzle3d", verifier(candidates, self.guest, claims))
        self.assertEqual((candidates["puzzle3d"] / "index.html").read_bytes(), b"old")
        with self.assertRaises(ValueError):
            verifier(self.candidates, self.guest, claims)

    def test_published_site_checks_each_served_file_against_its_receipt(self):
        files = [{"path": name, "bytes": len(data), "sha256": sha256(data).hexdigest()} for name, data in ((self.guest_name, self.guest), ("index.html", b"old"))]
        (self.root / ".semio-site.json").write_text(json.dumps({"version": 1, "files": files}))
        self.assertIn("puzzle3d", verifier(self.candidates, self.guest))
        self.entry.write_bytes(b"new")
        with self.assertRaises(ValueError):
            verifier(self.candidates, self.guest)


if __name__ == "__main__":
    unittest.main()
