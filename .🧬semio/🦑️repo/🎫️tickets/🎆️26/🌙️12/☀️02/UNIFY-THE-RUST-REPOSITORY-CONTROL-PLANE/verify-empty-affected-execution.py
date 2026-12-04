"""Compare live, empty execution and result-channel delivery through two public repo binaries."""
from pathlib import Path
import json
import os
from planner_workspace import run as run_planner
import sys
import tempfile

ticket = Path(__file__).resolve().parent
modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
fixture = json.loads(next(modules.glob("*library/*build/*test-file/*affected/*tests/direct-member.json")).read_text())
def native_verdict(stderr):
    phases = {(fields[2], fields[6]) for line in stderr.splitlines()
              if len(fields := line.split(b"\t")) == 7 and fields[0].isdigit()}
    return (b"cli.native.handler", b"test_file_plan::try_run") in phases and (b"cli.native.served", b"test-file") in phases

for lang in ("en", "de"):
    for flags in ([], ["--json"], ["--json", "--bail", "--remote-only"]):
        answers = []
        for index, binary in enumerate(sys.argv[1:]):
            env = {**os.environ, "SEMIO_LANGUAGE": lang, "SEMIO_SOURCE_SNAPSHOT_MODE": "off", "SEMIO_REPO_PROFILE": "1"}
            env.pop("SEMIO_TEST_FILE_RESULT", None)
            args = [binary, "test-file", "--affected", *flags, "--", fixture["empty"]]
            result = run_planner(args, env=env, capture_output=True, check=True, timeout=90)
            native = native_verdict(result.stderr)
            assert native == (index == 0), (binary, flags, result.stderr)
            notices = [line for line in result.stderr.splitlines() if line.startswith((b"[affected]", b"[betroffen]"))]
            assert len(notices) == 2, notices
            answers.append((result.stdout, notices))
            if "--json" in flags:
                assert json.loads(result.stdout) == {**fixture["emptyRun"], "bail": "--bail" in flags}
                with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as directory:
                    receipt = Path(directory)/"result.json"
                    receipt.write_text("previous verdict")
                    planned = run_planner([*args[:2], "--dry-run", *args[2:]], env={**env, "SEMIO_TEST_FILE_RESULT": str(receipt)}, capture_output=True, check=True, timeout=90)
                    assert json.loads(planned.stdout) == {"version":1,"files":[]}
                    assert receipt.read_text() == "previous verdict"
                    delivery = run_planner(args, env={**env, "SEMIO_TEST_FILE_RESULT": str(receipt)}, capture_output=True, check=True, timeout=90)
                    assert not delivery.stdout and receipt.read_bytes() == result.stdout.removesuffix(b"\n")
                    assert native_verdict(delivery.stderr) == (index == 0)
        assert answers[0] == answers[1], (lang, flags, answers)
        print(lang, flags, "matched", flush=True)
