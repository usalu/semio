
"""🧪 Verify the launcher keeps its expected digest and transpiler source paired."""

import importlib.util
import contextlib
import json
import io
import itertools
import sqlite3
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

TICKET = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("cad_smoke", TICKET / "smoke-canonical-cad.py")
SMOKE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SMOKE)


class CanonicalCadReferenceLaw(unittest.TestCase):
    def assert_reference(self, rebuild, managed=False, collected=False):
        requests = []
        digest = "f" * 64
        with tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as temporary:
            output = Path(temporary)
            cores = output / ("actual-transpilation" if rebuild else "native-stage/📐️cad/transpiled")
            reference = output / ("canonical-cad-start-reference.json" if collected else "published-reference.json")
            launch = ["smoke", "--server-only"]
            if collected:
                launch.append("--collect-managed-reference")
            elif managed:
                launch.extend(["--managed-reference", str(reference)])
            else:
                launch.append(digest)
                if rebuild:
                    launch.extend(["--transpiled", str(cores)])
            if rebuild:
                launch.append("--with-dependencies")

            def start(command, **options):
                requests.append(command)
                if command[2].endswith(":plugin-reference"):
                    options["stdout"].write('Planning selected reference\n{"identity":"published","version":1,"pluginId":"cad","mode":"prototype"}\n')
                else:
                    options["stdout"].write("serving cad for agent\n")
                options["stdout"].flush()
                return SimpleNamespace(poll=lambda: None, wait=lambda **_: 0)

            def verify(command, **_):
                requests.append(command)
                return SimpleNamespace(returncode=0)

            with patch.dict(SMOKE.os.environ, {"SEMIO_PLUGIN_CATALOG": str(output)}), \
                 patch.object(SMOKE, "GENERATED", output), patch("sys.argv", launch), \
                 patch.object(SMOKE.subprocess, "Popen", side_effect=start), \
                 patch.object(SMOKE.subprocess, "run", side_effect=verify), \
                 patch.object(SMOKE, "stop"), patch.object(SMOKE.urllib.request, "urlopen") as read:
                read.return_value.__enter__.return_value.status = 200
                self.assertEqual(SMOKE.main(), 0)

            flags = [] if rebuild else ["--exclude-dependencies"]
            self.assertEqual(requests[0], ["repo", "run", SMOKE.TARGET, *flags])
            if collected:
                self.assertEqual(requests[1][2], "@semio-tech/framework-os-dev:plugin-reference")
                self.assertEqual(requests[1][-3:], ["cad", "--catalog", str(output)])
                self.assertIn('"identity": "published"', reference.read_text())
                del requests[1]
            expected = ["--managed-reference", str(reference)] if managed or collected else [digest, str(cores)]
            self.assertEqual(requests[1][-2:], expected)
            self.assertEqual(Path(requests[2][-3]).name, "check-staged-descriptors.py")

    def test_incremental_launcher_readiness_matches_independent_sqlite_oracle(self):
        cases = json.loads((TICKET / "cad-launch-readiness-vectors.json").read_text())
        with contextlib.closing(sqlite3.connect(":memory:")) as oracle:
            for case in cases:
                with self.subTest(case=case["name"]), tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as folder:
                    path = Path(folder) / "launcher.log"
                    path.write_bytes(b"")
                    expected = 124
                    history = ""
                    oracle_http = iter(case["http"])
                    oracle_calls = 0
                    for index, code in enumerate(case["polls"]):
                        history += case["chunks"][index] if index < len(case["chunks"]) else ""
                        present, = oracle.execute("select instr(?, ?) > 0", (history, "serving cad for agent")).fetchone()
                        status = next(oracle_http, None) if code is None and present else None
                        if code is None and present:
                            oracle_calls += 1
                        verdict, = oracle.execute("select case when ? is not null then case when ? = 0 then 2 else ? end when ? = 200 then 0 else null end", (code, code, code, status)).fetchone()
                        if verdict is not None:
                            expected = verdict
                            break
                    self.assertEqual(expected, case["exit"])
                    self.assertEqual(oracle_calls, case["httpCalls"])
                    reads = []
                    class TrackedSource:
                        def __init__(self):
                            self.file = path.open("rb")
                        def __enter__(self):
                            return self
                        def __exit__(self, *_):
                            self.file.close()
                        def fileno(self):
                            return self.file.fileno()
                        def tell(self):
                            return self.file.tell()
                        def read(self, size):
                            result = self.file.read(size)
                            reads.append((size, len(result)))
                            return result
                    source_path = SimpleNamespace(open=lambda mode: TrackedSource())
                    ticks = iter(case["polls"])
                    chunks = iter(case["chunks"])
                    statuses = iter(case["http"])
                    observed = []
                    clock = [0]
                    def poll():
                        with path.open("ab") as output:
                            output.write(next(chunks, "").encode())
                        return next(ticks, None)
                    def get(*_args, **_kwargs):
                        status = next(statuses)
                        observed.append(status)
                        if status == "timeout":
                            raise TimeoutError()
                        return contextlib.nullcontext(SimpleNamespace(status=status))
                    def sleep(_):
                        clock[0] += 1
                    with patch.object(SMOKE.time, "monotonic", side_effect=lambda: clock[0]), \
                         patch.object(SMOKE.time, "sleep", side_effect=sleep), \
                         patch.object(SMOKE.urllib.request, "urlopen", side_effect=get):
                        result = SMOKE.wait_launcher(SimpleNamespace(poll=poll), source_path, "http://example.test/", 3, io.StringIO(), chunk_size=4)
                    expected_marker, = oracle.execute("select instr(?, ?) > 0", (path.read_text(), "serving cad for agent")).fetchone()
                    if case["exit"] == 0:
                        self.assertTrue(expected_marker)
                    self.assertEqual(result, expected)
                    self.assertTrue(all(0 < size <= 4 for size, _ in reads))
                    self.assertLessEqual(sum(count for _, count in reads), path.stat().st_size)
                    self.assertEqual(len(observed), case["httpCalls"])

    def test_dev_readiness_follows_the_original_owners_past_the_probe_window(self):
        spec = importlib.util.spec_from_file_location("dev_readiness", TICKET / "watch-dev-cad-http.py")
        watcher = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(watcher)
        with tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as folder:
            output = Path(folder)
            path = output / "dev-cad-proof.log"
            command = json.dumps(watcher.COMMAND)
            path.write_text(f"Owner PID 50156; awaiting [38536]\nStarting {command} with a required digest snapshot.\n")
            clock = [0]
            def advance(_):
                clock[0] += 15000
                with path.open("a") as source:
                    source.write("serving cad for agent\n")
            with (patch.object(watcher, "OUT", output),
                  patch.object(watcher, "confirmed_alive", side_effect=lambda pid: pid in (50156, 52362)),
                  patch.object(watcher.runpy, "run_path", return_value={"wait_launcher": SMOKE.wait_launcher}),
                  patch.object(SMOKE.time, "monotonic", side_effect=lambda: clock[0]),
                  patch.object(SMOKE.time, "sleep", side_effect=advance),
                  patch.object(SMOKE.urllib.request, "urlopen", return_value=contextlib.nullcontext(SimpleNamespace(status=200))) as read):
                with self.assertRaises(ValueError):
                    watcher.wait_owned_http(50157, 52362, "proof", io.StringIO())
                self.assertEqual(watcher.wait_owned_http(50156, 52362, "proof", io.StringIO()), 0)
                self.assertGreater(clock[0], 14400)
                read.assert_called_once_with(watcher.URL, timeout=2)

    def test_runtime_evidence_distinguishes_native_and_devcontainer_runs(self):
        cases = json.loads((TICKET / "cad-runtime-vectors.json").read_text(encoding="utf-8"))
        for case in cases:
            with self.subTest(case=case):
                witnessed = SMOKE.runtime_witness(case["system"], case["machine"], case["declaresContainer"], case["marker"])
                self.assertEqual(witnessed["runtime"], case["expected"])
                self.assertEqual(witnessed["architecture"], case["machine"])

    def test_wrong_runtime_is_refused_before_a_launcher_starts(self):
        launch = ["smoke", "--require-runtime=devcontainer", "--collect-managed-reference", "--with-dependencies"]
        with patch("sys.argv", launch), patch.object(SMOKE.platform, "system", return_value="Darwin"), \
             patch.object(SMOKE.subprocess, "Popen") as start, contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit) as failure:
                SMOKE.main()
            self.assertEqual(failure.exception.code, 2)
            start.assert_not_called()

    def test_live_prerequisite_gate_advances_only_after_both_exact_terminal_receipts(self):
        with tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as temporary:
            output = Path(temporary)
            renderer = output / "canonical-cad-renderer-wasm-after-lock-refusal.log"
            font = output / "canonical-cad-font-after-scheduler-lock-retry.log"
            renderer.write_text("graph verified\nRenderer producer batch exit 0\n")
            font.write_text("Font producer remains in admission\n")
            with patch.object(SMOKE, "GENERATED", output), patch.object(SMOKE.time, "sleep", side_effect=lambda _: font.write_text("Canonical CAD font producer exit 0\n")) as wait:
                self.assertEqual(SMOKE.await_managed_producers(io.StringIO(), 10), 0)
                wait.assert_called_once()

    def test_failed_or_nonterminal_prerequisite_cannot_launch(self):
        with tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as temporary:
            output = Path(temporary)
            font = output / "canonical-cad-font-after-scheduler-lock-retry.log"
            font.write_text("graph verified\nCanonical CAD font producer exit 3\n")
            with patch.object(SMOKE, "GENERATED", output):
                self.assertEqual(SMOKE.await_managed_producers(io.StringIO(), 10), 3)
                font.write_text("font still waiting\n")
                self.assertEqual(SMOKE.await_managed_producers(io.StringIO(), 0), 124)

    def test_exact_transpiler_reference_reaches_full_launch_verifier(self):
        self.assert_reference(rebuild=True)

    def test_published_reference_reaches_full_launch_verifier(self):
        self.assert_reference(rebuild=True, managed=True)

    def test_issued_publication_is_collected_after_the_full_launch(self):
        self.assert_reference(rebuild=True, collected=True)

    def test_preactivated_launch_keeps_its_exact_default_reference(self):
        self.assert_reference(rebuild=False)

    def test_exact_managed_smoke_terminal_before_canonical_launch(self):
        cases = json.loads((TICKET / "cad-canonical-managed-predecessor.json").read_text())
        managed = SMOKE.runpy.run_path(str(TICKET / "watch-cad-managed-after-warm.py"))
        suite = managed["SUITE"]
        with contextlib.closing(sqlite3.connect(":memory:")) as oracle:
            for case in cases:
                with self.subTest(case=case["name"]), tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as folder:
                    output = Path(folder)
                    label = "gated-case"
                    prefix = f"cad-managed-after-warm-{label}"
                    pid = 45
                    terminals = "\n".join(f"browser-managed exit {code}" for code in case["terminals"])
                    commands = case.get("commands", ["exact"])
                    starts = "".join("Starting browser-managed: " + json.dumps(managed["PHASES"][1][1] if mode == "exact" else ["repo", "test-file", "another-suite"], ensure_ascii=False) + "\n" for mode in commands)
                    (output / f"{prefix}-watch.log").write_text(f"Managed watcher PID {case['owner']}; awaiting [10]\n{starts}{terminals}\n")
                    item = {"file": suite, "mode": "suite", "suite": "cad-managed-browser", "status": "passed", "pass": case["browserPass"]}
                    (output / f"{prefix}-browser-managed.stdout.log").write_text(json.dumps({"version": 1, "status": "passed", "files": [item]}))
                    expected, = oracle.execute(
                        "select ? = ? and json_array_length(?) = 1 and json_extract(?, '$[0]') = 0 and ? > 0 and json_array_length(?) = 1 and json_extract(?, '$[0]') = 'exact'",
                        (case["owner"], pid, json.dumps(case["terminals"]), json.dumps(case["terminals"]), case["browserPass"], json.dumps(commands), json.dumps(commands)),
                    ).fetchone()
                    self.assertEqual(bool(expected), case["accepted"])
                    with patch.object(SMOKE, "GENERATED", output), patch.object(SMOKE.runpy, "run_path", return_value={**managed, "ALIVE": lambda _: False}):
                        self.assertEqual(SMOKE.await_managed_smoke(io.StringIO(), label, pid, 10) == 0, case["accepted"])

    def test_artifact_refusal_recovery_must_bind_owner_claim_and_executed_suite(self):
        managed = SMOKE.runpy.run_path(str(TICKET / "watch-cad-managed-after-warm.py"))
        job = "12345678-1234-1234-1234-123456789abc"
        prefix = "cad-managed-after-artifact-refusal"
        command = json.dumps(managed["PHASES"][1][1], ensure_ascii=False)
        cases = json.loads((TICKET / "cad-canonical-managed-predecessor.json").read_text())
        claims = (job, "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa")
        with contextlib.closing(sqlite3.connect(":memory:")) as oracle:
            for case, claimed_job in itertools.product(cases, claims):
                with self.subTest(case=case["name"], claim=claimed_job), tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as folder:
                    output = Path(folder)
                    owner = case["owner"]
                    terminals = "\n".join(f"browser-managed exit {code}" for code in case["terminals"])
                    passed = case["browserPass"]
                    accepted, = oracle.execute(
                        "select ? = 45 and ? = ? and json_array_length(?) = 1 and json_extract(?, '$[0]') = 0 and ? > 0",
                        (owner, job, claimed_job, json.dumps(case["terminals"]), json.dumps(case["terminals"]), passed),
                    ).fetchone()
                    (output / f"{prefix}-priority-wait.log").write_text(
                        f"Managed browser waiter PID {owner}; awaiting bound Hub job {job} and priority owners [32544]\n"
                        "Priority owners retired; checking exact Hub and Stdio terminals\n", encoding="utf-8"
                    )
                    (output / "cad-managed-artifact-refusal-recovery.claim.json").write_text(json.dumps({
                        "version": 1, "hubJob": claimed_job, "hubCustody": {"jobId": claimed_job},
                    }), encoding="utf-8")
                    (output / f"{prefix}-watch.log").write_text(f"Starting browser-managed: {command}\n{terminals}\n", encoding="utf-8")
                    item = {"file": managed["SUITE"], "mode": "suite", "suite": "cad-managed-browser", "status": "passed", "pass": passed}
                    (output / f"{prefix}-browser-managed.stdout.log").write_text(json.dumps({"version": 1, "status": "passed", "files": [item]}), encoding="utf-8")
                    with patch.object(SMOKE, "GENERATED", output), patch.object(SMOKE.runpy, "run_path", return_value={**managed, "ALIVE": lambda _: False}):
                        self.assertEqual(SMOKE.await_managed_smoke(io.StringIO(), None, 45, 10) == 0, bool(accepted))

    def test_managed_smoke_waits_for_exact_live_process(self):
        with patch.object(SMOKE.runpy, "run_path", return_value={"ALIVE": lambda pid: pid == 45}), \
             patch.object(SMOKE.time, "monotonic", side_effect=[0, 0, 3]), patch.object(SMOKE.time, "sleep") as wait:
            self.assertEqual(SMOKE.await_managed_smoke(io.StringIO(), "gated-case", 45, 2), 124)
            wait.assert_called_once()

    def test_incomplete_managed_attempt_refuses_before_launch(self):
        launch = ["smoke", "--collect-managed-reference", "--with-dependencies",
                  "--after-managed-label", "gated-case", "--managed-watcher-pid", "45"]
        with tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as folder:
            with patch.object(SMOKE, "GENERATED", Path(folder)), patch("sys.argv", launch), \
                 patch.object(SMOKE.runpy, "run_path", return_value={"ALIVE": lambda _: False}), \
                 patch.object(SMOKE.subprocess, "Popen") as start:
                self.assertEqual(SMOKE.main(), 2)
                start.assert_not_called()


if __name__ == "__main__":
    unittest.main()
