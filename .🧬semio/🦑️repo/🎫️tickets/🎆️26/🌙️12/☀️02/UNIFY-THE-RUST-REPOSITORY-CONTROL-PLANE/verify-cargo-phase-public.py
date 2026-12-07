"""🦀 Qualifies the native Cargo test-file phases against the retained public route."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

root = Path.cwd()
ticket = Path(__file__).resolve().parent
candidate, retained = (Path(arg).resolve(strict=True) for arg in sys.argv[1:3])
target_directory = root / "🧰️framework/🔨️modules/🏃️process/🪓️termination"
target = target_directory / ("🧪️tests/relay-observed.rs" if "--relay-test-source" in sys.argv[3:] else "🦀️.rs")
wait_seconds = int(os.environ.get("SEMIO_TEST_CARGO_PUBLIC_TIMEOUT", "900"))
marker = b"test-file.native-cargo.served"
boundary = b'"reason":"build-finished","success":true'
env = {**os.environ, "SEMIO_REPO_PROFILE": "1", "SEMIO_TEST_FILE_OFFLOAD": "never",
       "SEMIO_SOURCE_SNAPSHOT_MODE": "off", "SEMIO_REPO_SOURCE_MEMO": "on"}
evidence = Path(tempfile.mkdtemp(prefix="cargo-public-", dir=ticket / "🗑️generated"))


def record(name, program, status, output, error):
    (evidence / f"{name}.stdout").write_bytes(output)
    (evidence / f"{name}.stderr").write_bytes(error)
    (evidence / f"{name}.json").write_text(json.dumps({"program": str(program), "status": status}) + "\n")


def command(program, language):
    return [program, "--repo", root, "test-file", "--lang=" + language, "--json", "--", target]


def environment(program):
    if program != candidate or "--explicit-worker" not in sys.argv[3:]:
        return env
    wire = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🔣️.json"
    provider = json.loads(wire.read_bytes())["definitions"]["Port"]["const"]["environment"]
    return {**env, provider: str(program), "SEMIO_TOOL_REPO": str(program)}


def verdict(program, language, native):
    label = ("native" if native else "retained") + "-" + language
    with subprocess.Popen(command(program, language), cwd=root, env=environment(program), stdout=subprocess.PIPE, stderr=subprocess.PIPE) as run:
        try:
            output, error = run.communicate(timeout=wait_seconds)
        except subprocess.TimeoutExpired:
            run.send_signal(signal.SIGINT)
            output, error = run.communicate(timeout=15)
            record(label, program, run.returncode, output, error)
            raise AssertionError((output, error[-9000:])) from None
    record(label, program, run.returncode, output, error)
    assert run.returncode == 0 and (marker in error) == native, (output, error[-9000:])
    assert boundary in error and b"test-file:cargo-test" in error, error[-9000:]
    if native and "--require-count-verdict" in sys.argv[3:]:
        assert b"test-file.native-cargo.verdict" in error, error[-9000:]
    result = json.loads(output)
    row, = result["files"]
    assert result["status"] == row["status"] == "passed" and row["mode"] == "cargo" and row["pass"] > 0, result
    return {key: value for key, value in row.items()
            if key not in ("seconds", "runningMs", "schedulerWaitedMs", "waitedMs", "tail", "shared")}


def cancellation(scratch, preparation=False):
    if os.name != "posix":
        return
    pid_file = scratch / "cargo.pid"
    local = {**environment(candidate), "SEMIO_TEST_RELAY_OBSERVED_CHILD": "1", "SEMIO_TEST_RELAY_PUBLISH_PID": str(pid_file)}
    with (scratch / "stdout").open("wb") as out, (scratch / "stderr").open("wb") as error:
        with subprocess.Popen(command(candidate, "en"), cwd=root, env=local, stdout=out, stderr=error) as run:
            try:
                deadline = time.monotonic() + wait_seconds
                ready = lambda: marker in (scratch / "stderr").read_bytes() if preparation else pid_file.exists() and pid_file.stat().st_size
                while not ready() and run.poll() is None and time.monotonic() < deadline:
                    time.sleep(.025)
                assert ready(), (run.poll(), (scratch / "stderr").read_bytes()[-9000:])
                pid = None if preparation else int(pid_file.read_text())
                run.send_signal(signal.SIGINT)
                status = run.wait(timeout=15)
                assert status == 130, (status, (scratch / "stderr").read_bytes()[-9000:])
                if pid is not None:
                    for _ in range(50):
                        try:
                            os.kill(pid, 0)
                        except ProcessLookupError:
                            break
                        time.sleep(.1)
                    else:
                        raise AssertionError(f"Unreaped Cargo test process: {pid}")
            finally:
                if run.poll() is None:
                    run.terminate()
                    run.wait(timeout=15)
    error, output = (scratch / "stderr").read_bytes(), (scratch / "stdout").read_bytes()
    record("preparation-sigint" if preparation else "test-phase-sigint", candidate, status, output, error)
    assert not output and marker in error
    assert (b"test-file:cargo-test" in error) != preparation, error[-9000:]
    if preparation:
        print("SIGINT during Cargo preparation settled the public run without publishing a result", flush=True)
    else:
        print("SIGINT during the Cargo test phase reaped the harness without publishing a result", flush=True)


if __name__ == "__main__":
    print(f"Cargo public evidence in {evidence}", flush=True)
    preparation = "--preparation-cancel" in sys.argv[3:]
    if "--explicit-worker" in sys.argv[3:]:
        print("Using the exact registered repo executable as the fixture's native Cargo worker provider", flush=True)
    locales = {arg.removeprefix("--locale=") for arg in sys.argv[3:] if arg.startswith("--locale=")}
    if not preparation and "--cancel-only" not in sys.argv[3:]:
        for locale in ("en", "de"):
            if locales and locale not in locales:
                continue
            reference_only = "--retained-only" in sys.argv[3:]
            row = verdict(retained if reference_only else candidate, locale, not reference_only)
            print(f"{locale} {'retained' if reference_only else 'native'}: {json.dumps(row, ensure_ascii=False)}", flush=True)
            if not reference_only and "--native-only" not in sys.argv[3:]:
                previous = verdict(retained, locale, False)
                assert row == previous, (row, previous)
                print(f"{locale} native and retained Cargo verdicts agree", flush=True)
    if "--skip-cancel" not in sys.argv[3:] and "--retained-only" not in sys.argv[3:]:
        with tempfile.TemporaryDirectory(prefix="cargo-run-", dir=ticket / "🗑️generated") as scratch:
            cancellation(Path(scratch), preparation)
