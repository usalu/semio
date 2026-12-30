"""🧪️ Verify the receipt selection without launching or installing a browser build."""
import contextlib
import io
import json
import runpy
import sqlite3
import subprocess
import tempfile
import unittest
from unittest import mock
from pathlib import Path


ticket = Path(__file__).resolve().parent
release = runpy.run_path(str(ticket / "🐍️verify-and-install-native-remodel.py"))


class NativeReceiptTest(unittest.TestCase):
    def test_preflight_refusal_records_a_terminal_owner_status(self):
        output = io.StringIO()
        failure = subprocess.CalledProcessError(7, ["repo", "tools", "exec"])
        with contextlib.redirect_stdout(output), mock.patch.object(Path, "is_file", return_value=True), \
                mock.patch.object(Path, "read_text", return_value=""), mock.patch("time.sleep"), \
                mock.patch.object(subprocess, "run", side_effect=failure):
            with self.assertRaises(subprocess.CalledProcessError):
                runpy.run_path(str(ticket / "🐍️await-native-browser-site.py"), run_name="__main__")
        self.assertIn("Native browser-site owner exited 7", output.getvalue().splitlines())

    def test_waits_for_the_actual_stale_lock_report_before_starting(self):
        output = io.StringIO()
        command = ["repo", "tools", "exec"]
        stale = subprocess.CompletedProcess(command, 0, 'SEMIO_RELEASE_LOCK_GATE ["workspace"]\n')
        ready = subprocess.CompletedProcess(command, 0, "SEMIO_RELEASE_LOCK_GATE []\n")
        done = subprocess.CompletedProcess(command, 0)
        with contextlib.redirect_stdout(output), mock.patch.object(Path, "is_file", return_value=True), \
                mock.patch.object(Path, "open", mock.mock_open()), mock.patch("time.sleep"), \
                mock.patch.object(subprocess, "run", side_effect=[stale, ready, ready, done]) as run:
            with self.assertRaises(SystemExit) as result:
                runpy.run_path(str(ticket / "🐍️await-native-browser-site.py"), run_name="__main__")
        self.assertEqual(result.exception.code, 0)
        self.assertEqual(len(run.call_args_list), 4)
        self.assertEqual(run.call_args_list[-1].args[0], ["repo", "dev", "browser-site", "remodel", "release"])
        self.assertIn("Stale dependency scopes (1): workspace", output.getvalue().splitlines())

    def test_exact_repository_placement_reaches_the_governed_release_command(self):
        output = io.StringIO()
        command = ["repo", "tools", "exec"]
        ready = subprocess.CompletedProcess(command, 0, "SEMIO_RELEASE_LOCK_GATE []\n")
        done = subprocess.CompletedProcess(command, 0)
        flag = "--compiler-placement=repository"
        with contextlib.redirect_stdout(output), mock.patch("sys.argv", ["watcher", flag]), \
                mock.patch.object(Path, "is_file", return_value=True), mock.patch.object(Path, "open", mock.mock_open()), \
                mock.patch("time.sleep"), mock.patch.object(subprocess, "run", side_effect=[ready, ready, done]) as run:
            with self.assertRaises(SystemExit) as result:
                runpy.run_path(str(ticket / "🐍️await-native-browser-site.py"), run_name="__main__")
        self.assertEqual(result.exception.code, 0)
        self.assertEqual(run.call_args_list[-1].args[0], ["repo", "dev", "browser-site", "remodel", "release", flag])

    def test_named_release_attempts_isolate_logs_and_reject_path_components(self):
        logs = release["release_attempt_logs"]
        base = ticket / "🗑️generated" / "28"
        self.assertEqual(logs(ticket, None), base)
        self.assertEqual(logs(ticket, "case-state-1405"), base / "case-state-1405")
        for invalid in ("", "a/b", "../release", "a.b", "a" * 33, "Upper"):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                logs(ticket, invalid)

    def test_exact_record_roster(self):
        fixture = json.loads((ticket / "🔣️native-browser-handoff.json").read_text())
        record = fixture["record"]
        with sqlite3.connect(":memory:") as db:
            for case in fixture["cases"]:
                candidate = {**record, **case.get("record", {})}
                if "cores" in case:
                    candidate["nativeCores"] = case["cores"]
                companion = case.get("companion", record["path"])
                messages = [json.dumps(candidate)] * case.get("copies", 1)
                messages.append("Local site remodel: " + companion)
                cores = candidate.get("nativeCores")
                valid_cores = [core for core in cores or [] if core["pluginId"] == "remodel" and core["file"] == release["CORE"]]
                picked = valid_cores[0] if len(valid_cores) == 1 else {}
                oracle = db.execute(
                    "select json_type(?13, '$.version')='integer' and json_extract(?13, '$.version')=1 and ?1=1 and ?2=?3 and ?4='remodel' and ?5=?6 and substr(?5,1,1)='/' "
                    "and length(?7)=64 and ?7 not glob '*[^0-9a-f]*' and ?8=1 and ?9>0 "
                    "and length(?10)=64 and ?10 not glob '*[^0-9a-f]*' and substr(?11,1,1)='/' and ?11 like '%/'||?12",
                    (case.get("copies", 1), candidate["owner"], release["OWNER"], candidate["variant"],
                     candidate["path"], companion, candidate["receiptSha256"], len(valid_cores),
                     picked.get("bytes", 0), picked.get("sha256", ""), picked.get("path", ""), release["CORE"], json.dumps(candidate)),
                ).fetchone()
                with self.subTest(case=case["label"]):
                    self.assertEqual(bool(oracle[0]), case["accepted"])
                    if case["accepted"]:
                        observed = release["release_record"]("\n".join(messages))
                        self.assertEqual(observed, (
                            Path(record["path"]), record["receiptSha256"], Path(picked["path"]), picked["sha256"], picked["bytes"],
                        ))
                    else:
                        with self.assertRaises(ValueError):
                            release["release_record"]("\n".join(messages))

    def test_checkout_write_requires_browser_evidence_and_dry_run(self):
        generated = ticket / "🗑️generated"
        outcomes = {"browser failure": 1, "missing evidence": 1, "dry run failure": 2, "complete": 3}
        with tempfile.TemporaryDirectory(dir=generated) as directory:
            for index, (outcome, command_count) in enumerate(outcomes.items()):
                with self.subTest(outcome=outcome):
                    isolated = Path(directory) / str(index)
                    (isolated / "🗑️generated/28").mkdir(parents=True)
                    evidence = isolated / "🗑️generated/verified"
                    evidence.mkdir()
                    core = isolated / release["CORE"]
                    core.write_bytes(b"fixture")
                    candidate, pages = isolated / "candidate", isolated / "pages"
                    candidate.mkdir()
                    pages.mkdir()
                    log = isolated / "build.log"
                    digest = "a" * 64
                    record = {
                        "version": 1, "owner": release["OWNER"], "variant": "remodel",
                        "path": str(candidate), "receiptSha256": digest,
                        "nativeCores": [{"pluginId": "remodel", "file": core.name, "path": str(core), "sha256": digest, "bytes": 7}],
                    }
                    log.write_text(json.dumps(record) + "\nLocal site remodel: " + str(candidate) + "\n")

                    def command(args, **options):
                        """🧪️ Simulate owned browser and installer command results."""
                        if "stdout" in options:
                            if outcome == "browser failure":
                                raise subprocess.CalledProcessError(1, args)
                            options["stdout"].write(f"VERIFICATION_OUTPUT {evidence}\n".encode())
                            if outcome != "missing evidence":
                                (evidence / "browser-journeys-passed.json").write_text("{}")
                        elif args[-1] == "--dry-run" and outcome == "dry run failure":
                            raise subprocess.CalledProcessError(1, args)

                    with mock.patch("builtins.print"), mock.patch.object(subprocess, "run", side_effect=command) as run:
                        if outcome == "complete":
                            release["verify_and_install"](isolated, log, pages)
                        else:
                            error = ValueError if outcome == "missing evidence" else subprocess.CalledProcessError
                            with self.assertRaises(error):
                                release["verify_and_install"](isolated, log, pages)
                    self.assertEqual(len(run.call_args_list), command_count)
                    self.assertIn(str(isolated / "📜️verify-remodel-local-site.mjs"), run.call_args_list[0].args[0])
                    if command_count >= 2:
                        self.assertEqual(run.call_args_list[1].args[0][-1], "--dry-run")
                    if command_count == 3:
                        self.assertEqual(run.call_args_list[2].args[0][-1], str(pages))
                    self.assertEqual(list(pages.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
