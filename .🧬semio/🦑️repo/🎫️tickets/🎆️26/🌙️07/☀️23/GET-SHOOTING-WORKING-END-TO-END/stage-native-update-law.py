"""🧪️ Verify a Pages update can replace only the accepted Shooting core."""

from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
import runpy
from shutil import copytree
from subprocess import CalledProcessError
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest import TestCase, main
from unittest.mock import patch

stage = runpy.run_path(str(Path(__file__).with_name("stage-startup-update.py")))
generated = Path(__file__).parent / "🗑️generated"
core = stage["SHOOTING_CORE"]
part = f"{core}.gz.000"
receipt = stage["PACKED_RECEIPT"]
verify_paths = stage["verify_update_paths"]
verify_packed = stage["verify_packed_update"]
verify_files = stage["verify_module_files"]
verify_channel = stage["verify_module_channel"]
read_checkpoint = stage["read_stage_checkpoint"]
write_checkpoint = stage["write_stage_checkpoint"]
supervise = runpy.run_path(str(Path(__file__).with_name("release-current-shooting.py")))["main"]
install = runpy.run_path(str(Path(__file__).with_name("install-accepted-pages.py")))
verify_journey = install["verify_journey_report"]


class NativeUpdateLaw(TestCase):
    def test_browser_evidence_requires_a_successful_physical_run_with_the_exact_marker(self):
        verify = install["verified_browser_run"]
        with TemporaryDirectory(dir=generated) as directory:
            root = Path(directory)
            run = root / "run"
            run.mkdir()
            status = run / "run.json"
            log = run / "output.log"
            record = {"state": "finished", "exitCode": 0, "startedAtMs": 5}
            status.write_text(json.dumps(record))
            log.write_text("accepted fixture\n")
            self.assertEqual(verify(status, root, "accepted fixture"), record)
            with self.assertRaisesRegex(ValueError, "exact browser evidence"):
                verify(status, root, "previous fixture")
            log.write_text("accepted fixture\naccepted fixture\n")
            with self.assertRaisesRegex(ValueError, "exact browser evidence"):
                verify(status, root, "accepted fixture")
            record["exitCode"] = 1
            status.write_text(json.dumps(record))
            with self.assertRaisesRegex(RuntimeError, "exit code 1"):
                verify(status, root, "accepted fixture")

    def test_failed_browser_diagnostics_can_use_exact_receipts_from_successful_retests(self):
        verify = install["verified_browser_phases"]
        with TemporaryDirectory(dir=generated) as directory:
            root = Path(directory)
            primary = root / "primary"
            retry = root / "retry"
            primary.mkdir()
            retry.mkdir()
            started = {"state": "failed", "exitCode": 1, "startedAtMs": 5}
            (primary / "run.json").write_text(json.dumps(started))
            (retry / "run.json").write_text(json.dumps({"state": "finished", "exitCode": 0}))
            groups = install["BROWSER_PHASE_CASES"]
            (primary / "output.log").write_text("\n".join(f"Shooting browser cases v1 current {group}" for group in groups[1:]))
            (retry / "output.log").write_text(f"Shooting browser cases v1 stale {groups[0]}")
            with self.assertRaisesRegex(ValueError, "accessibility contrast"):
                verify(primary / "run.json", [retry / "run.json"], root, "current")
            (retry / "output.log").write_text(f"Shooting browser cases v1 current {groups[0]}")
            self.assertEqual(verify(primary / "run.json", [retry / "run.json"], root, "current"), started)

    def test_browser_runs_use_the_repository_browser_cache_unless_overridden(self):
        release = runpy.run_path(str(Path(__file__).with_name("release-after-native.py")))
        with TemporaryDirectory(dir=generated) as directory:
            cache = Path(directory)
            with patch.dict(release["run"].__globals__, {"PLAYWRIGHT_CACHE": cache}), patch("subprocess.run") as call:
                command = [*release["BROWSER"], "fixture"]
                release["run"](command, env={"UNRELATED": "retained"})
                self.assertEqual(call.call_args.kwargs["env"], {
                    "UNRELATED": "retained", "PLAYWRIGHT_BROWSERS_PATH": str(cache),
                })
                override = {"PLAYWRIGHT_BROWSERS_PATH": "override"}
                release["run"](command, env=override)
                self.assertEqual(call.call_args.kwargs["env"], override)
                release["run"](["fixture"], env={})
                self.assertEqual(call.call_args.kwargs["env"], {})

    def test_requires_the_same_channel_in_the_bridge_and_runtime(self):
        with TemporaryDirectory(dir=generated) as directory:
            module = Path(directory)
            host = module / "host.ts"
            bridge = module / "🌉️bridge.js"
            descriptor = module / "🔣️.json"
            host.write_text("export const APP_CHANNEL_VERSION = 29;\n")
            bridge.write_text("const HOST_CHANNEL = 28;\n")
            descriptor.write_text('{"executionProtocol":{"appChannelVersion":28}}')
            with self.assertRaisesRegex(ValueError, "must agree on app channel 29"):
                verify_channel(module, 29, host)
            bridge.write_text("const HOST_CHANNEL = 29;\n")
            with self.assertRaisesRegex(ValueError, "must agree on app channel 29"):
                verify_channel(module, 29, host)
            descriptor.write_text('{"executionProtocol":{"appChannelVersion":29}}')
            verify_channel(module, 29, host)

    def test_publisher_restores_the_prior_inventory_and_protected_files(self):
        publisher = next(Path("🧰️framework").glob("*/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts"))
        with TemporaryDirectory(dir=generated) as directory:
            root = Path(directory).resolve()

            def package(folder, edition):
                files = {
                    ".nojekyll": b"",
                    "index.html": f"<main>{edition}</main>".encode(),
                    "404.html": b"<main>Missing</main>",
                    f"assets/{edition}.js": b"export {};",
                }
                (folder / "assets").mkdir(parents=True)
                rows = []
                for name, body in sorted(files.items()):
                    path = folder / name
                    path.write_bytes(body)
                    rows.append({"path": name, "bytes": len(body), "sha256": stage["sha"](path)})
                receipt = folder / ".semio-site.json"
                receipt.write_text(json.dumps({"version": 1, "files": rows}), encoding="utf-8")
                return receipt

            prior = package(root / "prior", "prior")
            candidate = package(root / "candidate", "candidate")
            site = root / "pages"
            copytree(prior.parent, site)
            (site / "CNAME").write_text("3d-to-2d.semio-tech.com\n", encoding="utf-8")
            (site / "README.md").write_text("Release fixture\n", encoding="utf-8")

            def check_protected(folder):
                self.assertEqual((folder / "CNAME").read_text(), "3d-to-2d.semio-tech.com\n")
                self.assertEqual((folder / "README.md").read_text(), "Release fixture\n")

            promote = install["promote_exact"]
            with patch.dict(promote.__globals__, protect=check_protected):
                promote(publisher, site, candidate, stage["sha"](candidate), prior, stage["sha"](prior), root / "promote.log")
                self.assertTrue((site / "assets/candidate.js").is_file())
                page = site / "index.html"
                accepted = page.read_bytes()
                page.write_bytes(b"<main>concurrent edit</main>")
                with self.assertRaises(CalledProcessError):
                    promote(publisher, site, prior, stage["sha"](prior), candidate, stage["sha"](candidate), root / "refused.log")
                self.assertEqual(page.read_bytes(), b"<main>concurrent edit</main>")
                self.assertFalse((root / "refused.log").exists())
                page.write_bytes(accepted)
                promote(publisher, site, prior, stage["sha"](prior), candidate, stage["sha"](candidate), root / "restore.log")
                install["verify_installed"](site, prior)
            self.assertFalse((site / "assets/candidate.js").exists())
            self.assertTrue((site / "assets/prior.js").is_file())

    def test_installed_browser_failure_restores_the_pinned_prior_package(self):
        steps = []
        prior = Path("/prior/.semio-site.json")
        candidate = Path("/candidate/.semio-site.json")
        site = Path("/pages")
        executable = Path("core.wasm")
        args = SimpleNamespace(sibling=Path("browser"), publisher=Path("publisher.ts"), prior=prior,
                               prior_sha256="prior-digest", core=executable)
        smoke = install["smoke_installed"]

        def verify(folder, receipt, core=None):
            steps.append(("verify", folder, receipt, core))

        def promote(*arguments):
            steps.append(("promote", *arguments))

        def run(command, **kwargs):
            if command[-1] == "1,18":
                raise CalledProcessError(1, command)
            steps.append(("verify-retained", command[-3], command[-1]))

        with patch.dict(smoke.__globals__, run=run, verify_installed=verify, promote_exact=promote, sha=lambda _: "installed-digest"):
            with self.assertRaises(CalledProcessError):
                smoke(args, site, candidate, "candidate-digest", Path("pages.log"), {})
        self.assertEqual(steps, [
            ("verify", site, candidate, executable),
            ("verify-retained", prior.parent, prior),
            ("promote", args.publisher, site, prior, "prior-digest", candidate, "candidate-digest", Path("pages-rollback.log")),
            ("verify", site, prior, None),
        ])

    def test_stage_checkpoint_is_bound_to_the_stage_inputs(self):
        with TemporaryDirectory(dir=generated) as directory:
            path = Path(directory) / "stage.json"
            binding = {"coreSha256": "accepted-core", "siteSources": {"assets/main.js": "accepted-source"}}
            self.assertIsNone(read_checkpoint(path, binding))
            write_checkpoint(path, binding, "accepted-receipt")
            self.assertEqual(read_checkpoint(path, binding), "accepted-receipt")
            with self.assertRaisesRegex(ValueError, "different release inputs"):
                read_checkpoint(path, dict(binding, coreSha256="different-core"))
            with self.assertRaisesRegex(ValueError, "different release inputs"):
                read_checkpoint(path, dict(binding, siteSources={"assets/main.js": "different-source"}))

    def test_allowed_changes(self):
        verify_paths({"assets/main.js"}, False)
        verify_paths({part, receipt, "index.html", f'{stage["SHOOTING_MODULE"]}🌉️bridge.js'}, True)

    def test_refused_changes(self):
        for paths, native in (
            ({part, receipt}, False),
            ({receipt}, True),
            ({part}, True),
            ({part, receipt, "other.wasm"}, True),
            ({part + "0", receipt}, True),
            ({part[:-1] + "١", receipt}, True),
        ):
            with self.subTest(paths=paths, native=native), self.assertRaises(ValueError):
                verify_paths(paths, native)

    def test_packed_manifest_preserves_other_roles(self):
        other = {"path": "other.wasm", "sha256": "other"}
        old = {"path": core, "sha256": "old"}
        new = {"path": core, "sha256": "new"}
        baseline = {"files": [old, other]}
        verify_packed(baseline, {"files": [new, other]}, "new")
        for files in ([old, other], [new], [new, other, new]):
            with self.subTest(files=files), self.assertRaises(ValueError):
                verify_packed(baseline, {"files": files}, "new")

    def test_module_files_match_the_accepted_native_product(self):
        with TemporaryDirectory(dir=generated) as directory:
            root = Path(directory)
            bridge = root / "🌉️bridge.js"
            bridge.write_bytes(b"accepted browser bridge")
            roster = {f'{stage["SHOOTING_MODULE"]}{bridge.name}': (bridge.stat().st_size, stage["sha"](bridge))}
            verify_files(roster, root)
            bridge.write_bytes(b"modified browser bridge")
            with self.assertRaises(ValueError):
                verify_files(roster, root)

    def test_current_native_provenance_covers_both_product_source_trees(self):
        checker = runpy.run_path(str(Path(__file__).with_name("check-browser-release.py")))
        verify = checker["verify_live_product_sources"]
        plugin = "✏️s/🔌️plugins/🎥️shooting/"
        composition = "🌎️hub/🧩️compositions/🎥️shooting/"
        with TemporaryDirectory(dir=generated) as directory:
            workspace = Path(directory).resolve()
            first, second = plugin + "command.rs", composition + "component.rs"
            absent = composition + ".cargo/config.toml"
            for name in (first, second):
                file = workspace / name
                file.parent.mkdir(parents=True)
                file.write_bytes(name.encode())
            recorded = [[name, stage["sha"](workspace / name)] for name in (first, second)]
            recorded.append([absent, None])
            recorded.append(["unrelated/machine.rs", "a" * 64])
            self.assertEqual(verify(workspace, recorded), 3)
            with self.assertRaisesRegex(ValueError, "missing source tree"):
                verify(workspace, recorded[:1])
            with self.assertRaisesRegex(ValueError, "duplicate source row"):
                verify(workspace, recorded + recorded[:1])
            file = workspace / second
            before = file.read_bytes()
            file.write_bytes(b"edited")
            with self.assertRaisesRegex(ValueError, "component.rs"):
                verify(workspace, recorded)
            file.write_bytes(before)
            new = workspace / absent
            new.parent.mkdir()
            new.write_bytes(b"new build configuration")
            with self.assertRaisesRegex(ValueError, "config.toml"):
                verify(workspace, recorded)

    def test_source_pins_survive_the_browser_queue_and_publication_handoff(self):
        verify = runpy.run_path(str(Path(__file__).with_name("release-after-native.py")))["verify_stage_inputs"]
        with TemporaryDirectory(dir=generated) as directory:
            workspace = Path(directory).resolve()
            candidate = workspace / "candidate"
            source = workspace / "site.ts"
            source.write_text("export const preview = true;")
            checkpoint = workspace / "stage.json"
            record = {"receiptSha256": "accepted", "binding": {
                "candidate": str(candidate), "siteSources": {"site.ts": stage["sha"](source)}, "nativeSources": [],
            }}
            checkpoint.write_text(json.dumps(record))
            expected = stage["sha"](checkpoint)

            verify(workspace, checkpoint, expected, candidate, "accepted")
            with self.assertRaisesRegex(ValueError, "different staged package"):
                verify(workspace, checkpoint, expected, candidate, "other")
            source.write_text("export const preview = false;")
            with self.assertRaisesRegex(ValueError, "release source changed: site.ts"):
                verify(workspace, checkpoint, expected, candidate, "accepted")
            record["binding"]["siteSources"]["site.ts"] = stage["sha"](source)
            checkpoint.write_text(json.dumps(record))
            with self.assertRaisesRegex(ValueError, "stage checkpoint changed"):
                verify(workspace, checkpoint, expected, candidate, "accepted")

    def test_journey_report_belongs_to_the_candidate_and_current_run(self):
        with TemporaryDirectory(dir=generated) as directory:
            root = Path(directory).resolve()
            candidate = root / "candidate"
            different = root / "different"
            output = root / "journey"
            for path in (candidate, different, output):
                path.mkdir()
            report = {"folder": str(candidate), "journeys": [{"id": number, "status": "pass"} for number in range(1, 19)]}
            receipt = output / "report-.json"
            receipt.write_text(json.dumps(report), encoding="utf-8")
            verify_journey(output, candidate, {"startedAtMs": 0})
            with self.assertRaisesRegex(ValueError, "does not cover the staged candidate"):
                verify_journey(output, different, {"startedAtMs": 0})
            with self.assertRaisesRegex(ValueError, "belongs to a previous run"):
                verify_journey(output, candidate, {"startedAtMs": receipt.stat().st_mtime_ns // 1_000_000 + 1})

    def test_separate_publisher_accepts_only_the_current_receipt_proof(self):
        class ReachedJourneyVerification(Exception):
            pass

        def reached_journey(*_):
            raise ReachedJourneyVerification

        with TemporaryDirectory(dir=generated) as directory:
            root = Path(directory).resolve()
            candidate, destination = root / "candidate", root / "destination"
            candidate.mkdir()
            destination.mkdir()
            package = candidate / ".semio-site.json"
            prior = root / "prior.json"
            native = root / "component.wasm"
            for path, data in ((package, b"staged receipt"), (prior, b"prior receipt"), (native, b"core")):
                path.write_bytes(data)
            digest = stage["sha"](package)
            acceptance = runpy.run_path(str(Path(__file__).with_name("accept-startup-update.py")))["main"]
            stdout = StringIO()
            with patch.dict(acceptance.__globals__, {"run": lambda *a, **k: None}), redirect_stdout(stdout):
                self.assertEqual(acceptance(["--sibling", str(root), "--candidate", str(candidate)]), digest)

            status = root / "run.json"
            status.write_text(json.dumps({"state": "finished", "exitCode": 0, "startedAtMs": 0}))
            log = root / "output.log"
            arguments = [
                "--acceptance-status", str(status), "--native-core-sha256", stage["sha"](native),
                "--sibling", str(root), "--candidate", str(candidate), "--candidate-sha256", digest,
                "--destination", str(destination), "--prior", str(prior), "--prior-sha256", stage["sha"](prior),
                "--core", str(native), "--publisher", str(root / "publisher.ts"),
            ]
            publish = install["main"]
            evidence = stdout.getvalue()
            with patch.dict(publish.__globals__, {"verify_journey_report": reached_journey}):
                log.write_text(evidence)
                with self.assertRaises(ReachedJourneyVerification):
                    publish(arguments)
                for invalid in (evidence + evidence, evidence.replace(digest, "a" * 64)):
                    log.write_text(invalid)
                    with self.assertRaisesRegex(ValueError, "Missing complete browser acceptance"):
                        publish(arguments)

    def test_interrupted_staging_retries_without_reusing_a_partial_path(self):
        accessibility = runpy.run_path(str(Path(__file__).with_name("stage-accessibility-update.py")))["main"]
        with TemporaryDirectory(dir=generated) as directory:
            root = Path(directory).resolve()
            source = root / "changed.ts"
            source.write_text("export const value = 1;")
            attempts = []

            def prepare(command, **_):
                path = lambda option: Path(command[command.index(option) + 1])
                raw, candidate, proof = (path(option) for option in ("--raw", "--candidate", "--stage-checkpoint"))
                attempts.append((raw, candidate, proof))
                if len(attempts) == 1:
                    raw.mkdir()
                    (raw / "partial").write_text("unfinished bundle")
                    raise CalledProcessError(1, command)
                if len(attempts) == 2:
                    self.assertFalse(raw.exists())
                    self.assertFalse(candidate.exists())
                    raw.mkdir()
                    candidate.mkdir()
                    proof.write_text("{}")

            pin = ["--current-library", "--native-core-sha256", "a" * 64, "--stage-checkpoint", str(root / "b4-stage.json")]
            with patch.dict(accessibility.__globals__, {
                "OUTPUT": root, "WORKSPACE": root, "SOURCES": [source], "LIBRARY_SOURCES": [], "NATIVE_SOURCES": [],
            }), patch("subprocess.run", side_effect=prepare):
                with self.assertRaises(CalledProcessError):
                    accessibility(pin)
                candidate, checkpoint = accessibility(pin)
                self.assertEqual((candidate, checkpoint), attempts[1][1:])
                self.assertNotEqual(attempts[0], attempts[1])
                self.assertTrue((attempts[0][0] / "partial").is_file())
                self.assertEqual(accessibility(pin), (candidate, checkpoint))
                self.assertEqual(attempts[1], attempts[2])
                source.write_text("export const value = 2;")
                self.assertNotEqual(accessibility(pin)[0], candidate)
                self.assertNotEqual(attempts[2], attempts[3])

    def test_site_snapshot_pins_are_independent_of_live_web_edits(self):
        release = runpy.run_path(str(Path(__file__).with_name("release-after-native.py")))
        verify, sha = release["verify_stage_inputs"], release["sha"]
        with TemporaryDirectory(dir=generated) as temporary:
            directory = Path(temporary)
            workspace = directory / "live"
            workspace.mkdir()
            (workspace / "site.ts").write_text("unfinished live changes")
            (workspace / "native.rs").write_text("native source")
            staging = directory / "snapshot"
            staging.mkdir()
            (staging / "site.ts").write_text("captured release source")
            site_sha = sha(staging / "site.ts")
            rows = staging / ".snapshot.rows"
            rows.write_text(f"f\tsite.ts\t{site_sha}\t-\n")
            digest = sha(rows)
            snapshot = staging.rename(directory / digest[:12])
            (snapshot / ".snapshot.json").write_text(json.dumps({
                "version": 1, "origin": str(workspace), "digest": digest,
            }))
            candidate = directory / "candidate"
            checkpoint = directory / "stage.json"
            checkpoint.write_text(json.dumps({
                "binding": {
                    "candidate": str(candidate), "siteSources": {"site.ts": site_sha},
                    "nativeSources": [["native.rs", sha(workspace / "native.rs")]],
                    "siteSnapshot": {"path": str(snapshot), "digest": digest},
                },
                "receiptSha256": "staged",
            }))
            verify(workspace, checkpoint, sha(checkpoint), candidate, "staged")
            reviewed = directory / "site-patch.json"
            revised = directory / "revised-source"
            revised.write_text("captured release with repair")
            patch = {
                "version": 1, "path": "site.ts", "baseSha256": site_sha, "resultSha256": sha(revised),
                "replacements": [{"before": "source", "after": "with repair"}],
            }
            reviewed.write_text(json.dumps(patch))
            completed = json.loads(checkpoint.read_text())
            completed["binding"]["sitePatch"] = release["site_patch_binding"](reviewed, snapshot, {"site.ts"})
            checkpoint.write_text(json.dumps(completed))
            verify(workspace, checkpoint, sha(checkpoint), candidate, "staged")
            reviewed.write_text(json.dumps(patch, indent=2))
            with self.assertRaisesRegex(ValueError, "renderer patch changed"):
                verify(workspace, checkpoint, sha(checkpoint), candidate, "staged")
            reviewed.write_text(json.dumps(patch))
            (snapshot / "site.ts").write_text("changed snapshot file")
            with self.assertRaisesRegex(ValueError, "source changed"):
                verify(workspace, checkpoint, sha(checkpoint), candidate, "staged")
            (snapshot / "site.ts").write_text("captured release source")
            (snapshot / ".snapshot.rows").write_text("changed inventory")
            with self.assertRaisesRegex(ValueError, "snapshot inventory"):
                verify(workspace, checkpoint, sha(checkpoint), candidate, "staged")

    def test_site_catalog_uses_the_verified_native_descriptor_pair(self):
        settle = runpy.run_path(str(Path(__file__).parents[3] / "🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/site-settle.py"))
        install = settle["install_native_descriptor"]
        sha = stage["sha"]
        with TemporaryDirectory(dir=generated) as temporary:
            directory = Path(temporary)
            module = directory / "modules/🎥️shooting"
            module.mkdir(parents=True)
            core = module / "semio_hub_shooting_component.core.wasm"
            core.write_bytes(b"verified Wasm")
            receipt = directory / "modules/.r/🎥️shooting/receipt.json"
            receipt.parent.mkdir(parents=True)
            files = {"🔣️.json": b'{"executionProtocol":{"appChannelVersion":29}}', "🛂️.descriptor.semio": b"verified descriptor"}
            for name, body in files.items():
                (module / name).write_bytes(body)
            receipt.write_text(json.dumps({"files": [
                {"path": name, "bytes": len(body), "sha256": sha(module / name)}
                for name, body in files.items()
            ]}))
            frozen = directory / "frozen"
            frozen.mkdir()
            install(frozen, module, sha(core))
            pair = frozen / "🌎️hub/🧩️compositions/🎥️shooting/🧩️component"
            self.assertEqual({name: (pair / name).read_bytes() for name in files}, files)
            (module / "🔣️.json").write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "descriptor"):
                install(frozen, module, sha(core))
            self.assertEqual((pair / "🔣️.json").read_bytes(), files["🔣️.json"])

    def test_release_requires_browser_acceptance_of_the_staged_receipt(self):
        steps = []
        commands = {}
        root = Path(__file__).parent

        def finish(phase, result):
            def execute(argv, **kwargs):
                steps.append(phase)
                commands[phase] = argv
                return result
            return execute

        stage_config = {
            "main": finish("stage", (root / "selected-stage", root / "stage-checkpoint.json")),
            "OUTPUT": root,
            "SIBLING": root,
            "CORE": root / "core.wasm",
            "WORKSPACE": root.parent,
            "BASELINE": root / ".semio-site.json",
            "BASELINE_SHA": "previous",
        }
        cases = {
            "release-after-native.py": {
                "wait_for_native": finish("native", None), "sha": lambda _: "checkpoint",
                "verify_stage_inputs": lambda *args: steps.append("source-proof"),
            },
            "stage-accessibility-update.py": stage_config,
            "install-accepted-pages.py": {"main": finish("install", None)},
        }
        arguments = ["--native-status", "native.json", "--publisher", "publisher.ts"]
        with patch("runpy.run_path", side_effect=lambda path: cases[Path(path).name]):
            cases["accept-startup-update.py"] = {"main": finish("accept", "different"), "sha": lambda _: "staged"}
            with self.assertRaisesRegex(ValueError, "differs from the staged package"):
                supervise(arguments)
            self.assertEqual(steps, ["native", "stage", "source-proof", "accept"])
            steps.clear()
            cases["accept-startup-update.py"]["main"] = finish("accept", "staged")
            supervise(arguments)
            self.assertEqual(steps, ["native", "stage", "source-proof", "accept", "install"])
            steps.clear()
            pin = ["--native-core-sha256", "a" * 64]
            supervise([*pin, "--publisher", "publisher.ts"])
            self.assertEqual(steps, ["stage", "source-proof", "accept", "install"])
            self.assertEqual(commands["stage"][1:3], pin)
            self.assertEqual(commands["install"][:2], pin)
            for phase in ("accept", "install"):
                self.assertEqual(commands[phase][commands[phase].index("--candidate") + 1], str(root / "selected-stage"))
            checkpoint = commands["install"].index("--stage-inputs")
            self.assertEqual(commands["install"][checkpoint + 1:checkpoint + 3], [str(root / "stage-checkpoint.json"), "checkpoint"])
            steps.clear()

            def reject_source_drift(*_):
                raise ValueError("A release source changed")

            cases["release-after-native.py"]["verify_stage_inputs"] = reject_source_drift
            with self.assertRaisesRegex(ValueError, "release source changed"):
                supervise([*pin, "--publisher", "publisher.ts"])
            self.assertEqual(steps, ["stage"])


if __name__ == "__main__":
    main()
