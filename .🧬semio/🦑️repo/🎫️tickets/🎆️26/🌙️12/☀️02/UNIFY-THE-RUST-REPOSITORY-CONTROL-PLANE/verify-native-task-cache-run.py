"""🧾 Check task-cache output, its ordinary Run receipt and SIGINT through the real frontend."""
from pathlib import Path
import hashlib
import json
import os
import re
import select
import signal
import statistics
import subprocess
import sys
import time

ticket = Path(__file__).parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
candidate, predecessor = (Path(arg).resolve() for arg in sys.argv[1:3])
native_env = dict(os.environ, SEMIO_REPO_PROFILE="1")
for key in ["SEMIO_RUNTIME", "SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID"]:
    native_env.pop(key, None)
command = ["cache", "status", "--tasks", "--tool=semio"]
subject = hashlib.sha256(candidate.read_bytes()).hexdigest()

def receipt(output, pid, code):
    match = re.search(rb"^Run (\S+): output and log are kept on this machine in (.*?) / Lauf ", output, re.MULTILINE)
    assert match, output[:2000]
    directory = Path(os.fsdecode(match[2]))
    record = json.loads((directory / "run.json").read_bytes())
    assert record["pid"] == pid and record["exitCode"] == code and record["state"] == "finished", record
    assert record["id"] == os.fsdecode(match[1]), record
    return directory, record

def run(binary, lang, flags=(), environment=native_env):
    start = time.monotonic_ns()
    with subprocess.Popen([binary, f"--lang={lang}", *flags, *command], cwd=root,
                          env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as process:
        stdout, stderr = process.communicate(timeout=90)
        return process.pid, process.returncode, stdout, stderr, (time.monotonic_ns() - start) / 1e6

observed = []
for lang in ["en", "de"]:
    reference = run(predecessor, lang)
    assert reference[1] == 0 and b"door.runtime" in reference[3], reference[1:]
    for flags in [(), ("--json",)]:
        case = run(candidate, lang, flags)
        assert case[1] == 0, case[1:]
        directory, record = receipt(case[3], case[0], 0)
        assert b"cache.tasks.native-served" in case[3] and b"door.runtime" not in case[3], case[3]
        assert case[2] == reference[2] == (directory / "output.log").read_bytes(), (case[2], reference[2])
        assert record["command"] == " ".join(["repo", f"--lang={lang}", *flags, *command]), record
        observed.append({"language": lang, "globalJson": bool(flags), "nativeMs": case[4], "predecessorMs": reference[4],
                         "stdout": json.loads(case[2]), "run": record["id"]})

retained = dict(native_env, SEMIO_RUNTIME="bun")
before, after = [], []
for index in range(5):
    order = [retained, native_env] if index % 2 == 0 else [native_env, retained]
    answers = [run(candidate, "en", ("--json",), environment) for environment in order]
    old, new = answers if index % 2 == 0 else list(reversed(answers))
    assert old[1] == new[1] == 0 and old[2] == new[2], (old[1:], new[1:])
    assert b"door.runtime" in old[3] and b"cache.tasks.native-served" in new[3], (old[3], new[3])
    before.append(old[4])
    after.append(new[4])

interrupts = []
if os.name == "posix":
    for lang in ["en", "de"]:
        with subprocess.Popen([candidate, "--lang=" + lang, *command], cwd=root, env=native_env,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE) as process:
            assert select.select([process.stderr], [], [], 5)[0]
            started = process.stderr.readline()
            started_at = time.monotonic_ns()
            process.send_signal(signal.SIGINT)
            stdout, stderr = process.communicate(timeout=5)
            elapsed = (time.monotonic_ns() - started_at) / 1e6
            assert process.returncode == 130 and stdout == b"", (process.returncode, stdout, stderr)
            _, record = receipt(started + stderr, process.pid, 130)
            assert b"cache.tasks.native-served" not in stderr and b"door.runtime" not in stderr, stderr
            interrupts.append({"language": lang, "signalToExitMs": elapsed, "run": record["id"]})

assert hashlib.sha256(candidate.read_bytes()).hexdigest() == subject
report = {"subject": subject, "public": observed, "interrupts": interrupts,
          "paired": {"retainedMs": before, "nativeMs": after,
                     "retainedMedianMs": statistics.median(before), "nativeMedianMs": statistics.median(after)}}
(generated / "routes" / "native-task-cache-run.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps(report, ensure_ascii=False))
