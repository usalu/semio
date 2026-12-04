"""🧪 Exercise actual replay recovery with synthetic managed process exits."""

import contextlib
import http.server
import importlib.util
import io
import json
import select
from pathlib import Path
import subprocess
import sys
import threading
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("xlsx_replay", Path(__file__).with_name("xlsx-replay.py"))
replay_driver = importlib.util.module_from_spec(spec)
spec.loader.exec_module(replay_driver)
replay_driver.check_core = lambda _: None


class Host:
    def __init__(self):
        self.status = None

    def poll(self):
        return self.status


class ReplayHostTests(unittest.TestCase):
    def exercise(self, scenario):
        hosts = []
        calls = []

        def start():
            hosts.append(Host())
            return hosts[-1]

        def replay(name, source, saved, retry):
            calls.append((name, retry))
            scenario(name, hosts[-1], retry)

        cases = [(name, name) for name in ("first", "second")]
        with contextlib.redirect_stdout(io.StringIO()):
            replay_driver.replay_cases("strict", "pin", cases, ["one", "two"], start, replay)
        return len(hosts), calls

    def test_retries_interrupted_case_and_continues(self):
        def scenario(name, host, retry):
            if name == "first" and not retry:
                host.status = -15
                raise replay_driver.BrowserExecutionError("interrupted browser")

        self.assertEqual(self.exercise(scenario), (2, [("first", False), ("first", True), ("second", False)]))

    def test_restarts_between_cases(self):
        def scenario(name, host, retry):
            if name == "first":
                host.status = -15

        self.assertEqual(self.exercise(scenario), (2, [("first", False), ("second", False)]))

    def test_does_not_retry_product_failure(self):
        def scenario(name, host, retry):
            if name == "first":
                self.assertFalse(retry)
                raise ValueError("invalid saved package")

        with self.assertRaisesRegex(RuntimeError, "Failed strict cases: first"):
            self.exercise(scenario)

    def test_rejects_invalid_package_after_host_exit(self):
        def scenario(name, host, retry):
            if name == "first" and not retry:
                host.status = -15
                raise ValueError("invalid saved package")

        with self.assertRaisesRegex(RuntimeError, "Failed strict cases: first"):
            self.exercise(scenario)

    def test_readiness_waits_for_a_successful_http_response(self):
        requests = []

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                requests.append(self.path)
                self.send_response(503 if len(requests) == 1 else 200)
                self.end_headers()

            def log_message(self, *_):
                pass

        with http.server.HTTPServer(("127.0.0.1", 0), Handler) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            try:
                with patch.object(replay_driver, "PORT", server.server_port):
                    replay_driver.ready(Host())
                self.assertEqual(requests, ["/", "/"])
            finally:
                server.shutdown()
                thread.join(timeout=5)

    def test_browser_cases_ignore_inherited_scenario_controls(self):
        fixture = json.loads(Path(__file__).with_name("xlsx-replay-case-environment.json").read_text())
        context = dict(fixture["inherited"], XLSX_REPLAY_PROFILE=fixture["profile"],
                       XLSX_REPLAY_CORE_SHA256=fixture["core"], XLSX_REPLAY_URL=fixture["url"])
        for case in fixture["cases"]:
            with self.subTest(case=case["name"]), patch.object(replay_driver, "run") as run:
                replay_driver.replay_case(fixture["profile"], fixture["core"], case["name"],
                                          Path("input.xlsx"), Path("saved.xlsx"), context, Path("."), Path("schema.py"))
                browser_env = run.call_args_list[0].args[2]
                for key in fixture["inherited"]:
                    if not key.upper().startswith("XLSX_REPLAY_"):
                        self.assertEqual(browser_env[key], context[key])
                    elif key in case["expected"]:
                        self.assertEqual(browser_env[key], case["expected"][key])
                    else:
                        self.assertNotIn(key, browser_env)
                for key in ("XLSX_REPLAY_PROFILE", "XLSX_REPLAY_CORE_SHA256", "XLSX_REPLAY_URL"):
                    self.assertEqual(browser_env[key], context[key])

    def test_sheet_removal_verifies_all_history_artifacts(self):
        arguments = ("strict", "pin", "sheet-removal", Path("input.xlsx"), Path("saved.xlsx"), {}, Path("."), Path("schema.py"))
        with patch.object(replay_driver, "run") as run:
            replay_driver.replay_case(*arguments)
        browser_env = run.call_args_list[0].args[2]
        self.assertEqual(browser_env["XLSX_REPLAY_REMOVE_SHEET"], "1")
        self.assertEqual(browser_env["XLSX_REPLAY_BEFORE_UNDO_PATH"], "saved-before-undo.xlsx")
        self.assertEqual(browser_env["XLSX_REPLAY_UNDO_PATH"], "saved-undo.xlsx")
        checks = [tuple(item.args[0][-6:]) for item in run.call_args_list if item.args[1].name.endswith("-package.log")]
        self.assertEqual([command[-4:] for command in checks[:-1]], [
            ("check", "strict", "before", "saved-undo.xlsx"),
            ("check", "strict", "after", "saved-before-undo.xlsx"),
        ])
        self.assertEqual(checks[-1], ("check", "strict", "after", "saved.xlsx", "--redo-baseline", "saved-before-undo.xlsx"))

    def test_only_browser_runner_failures_are_classified_for_recovery(self):
        arguments = ("strict", "pin", "pooled", Path("input.xlsx"), Path("saved.xlsx"), {}, Path("."), Path("schema.py"))
        with patch.object(replay_driver, "run", side_effect=RuntimeError("browser failed")):
            with self.assertRaisesRegex(replay_driver.BrowserExecutionError, "browser failed"):
                replay_driver.replay_case(*arguments)
        with patch.object(replay_driver, "run", side_effect=[None, ValueError("invalid saved package")]):
            with self.assertRaisesRegex(ValueError, "invalid saved package"):
                replay_driver.replay_case(*arguments)

    def test_stops_after_second_host_exit(self):
        def scenario(name, host, retry):
            host.status = -15
            raise replay_driver.BrowserExecutionError("browser interrupted")

        with self.assertRaisesRegex(RuntimeError, "Replay host exited again"):
            self.exercise(scenario)

    def test_recovers_a_real_child_exit(self):
        children = []
        calls = []

        def start():
            child = subprocess.Popen(
                [sys.executable, "-c", "import sys; sys.stdin.buffer.read(1); raise SystemExit(75)"],
                stdin=subprocess.PIPE,
            )
            children.append(child)
            return child

        def replay(name, source, saved, retry):
            calls.append((name, retry))
            if name == "first" and not retry:
                children[-1].stdin.write(b"q")
                children[-1].stdin.flush()
                self.assertEqual(children[-1].wait(timeout=5), 75)
                raise replay_driver.BrowserExecutionError("interrupted browser")

        try:
            with contextlib.redirect_stdout(io.StringIO()):
                replay_driver.replay_cases("strict", "pin", [("first", None), ("second", None)], ["one", "two"], start, replay)
            self.assertEqual(len(children), 2)
            self.assertEqual(calls, [("first", False), ("first", True), ("second", False)])
        finally:
            for child in children:
                child.stdin.close()
                child.wait(timeout=5)

    @unittest.skipIf(replay_driver.os.name == "nt", "POSIX process groups")
    def test_releases_listener_after_group_leader_exits(self):
        child_code = (
            "import socket; "
            "s=socket.socket(); s.bind(('127.0.0.1',0)); s.listen(); "
            "print(s.getsockname()[1], flush=True); "
            "input()"
        )
        leader_code = (
            "import subprocess,sys; "
            "subprocess.Popen([sys.executable,'-c',sys.argv[1]])"
        )
        with subprocess.Popen(
            [sys.executable, "-c", leader_code, child_code],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            **replay_driver.owned_process_group(),
        ) as leader:
            try:
                port = int(leader.stdout.readline())
                self.assertEqual(leader.wait(timeout=5), 0)
                replay_driver.terminate(leader)
                self.assertTrue(select.select([leader.stdout], [], [], 5)[0])
                self.assertEqual(leader.stdout.read(), b"")
                with replay_driver.socket.socket() as replacement:
                    replacement.bind(("127.0.0.1", port))
            finally:
                try:
                    replay_driver.os.killpg(leader.pid, replay_driver.signal.SIGKILL)
                except ProcessLookupError:
                    pass

    def test_source_digest_drift_is_never_retried(self):

        def scenario(name, host, retry):
            self.assertFalse(retry)
            host.status = -15
            raise replay_driver.CoreDigestMismatch("digest changed")

        with self.assertRaises(replay_driver.CoreDigestMismatch):
            self.exercise(scenario)


if __name__ == "__main__":
    unittest.main()
