"""🧷 Exercise real out-of-tree process attachments through the native public capacity owner."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).resolve().parent
workspace = Path.cwd().resolve()
generated = ticket / "🗑️generated"
if "--leaf" in sys.argv:
    time.sleep(120)
    raise SystemExit(0)

def stop_root(_signal, _frame):
    raise SystemExit(0)

if "--footprint" in sys.argv:
    signal.signal(signal.SIGTERM, stop_root)
    footprint = bytearray(80 * 1048576)
    for index in range(0, len(footprint), 4096):
        footprint[index] = 127
    leaf = subprocess.Popen([sys.executable, __file__, "--leaf"]) if "--branch" in sys.argv else None
    try:
        print(json.dumps({"pid": os.getpid(), "leaf": leaf.pid if leaf else None}), flush=True)
        for task in sys.stdin:
            if task.strip():
                work = json.loads(task)
                child = subprocess.run(work["command"], env=work["environment"], cwd=work["directory"],
                                       text=True, capture_output=True, timeout=30)
                print(json.dumps({"code": child.returncode, "stderr": child.stderr, "stdout": child.stdout}), flush=True)
    finally:
        if leaf is not None:
            leaf.terminate()
            leaf.wait(timeout=10)
    raise SystemExit(0)

binary = Path(sys.argv[1]).resolve(strict=True)
exclusive = "--exclusive" in sys.argv
actor = generated / "capacity-lock-actor"
base = {key: value for key, value in os.environ.items()
        if not key.startswith(("SEMIO_HOST_CAPACITY_", "SEMIO_AGENT_SESSION"))
        and key not in {"SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID", "SEMIO_SCHEDULED_JOB", "SEMIO_TOOL_REPO", "SEMIO_REPO_BINARY"}}
with tempfile.TemporaryDirectory(prefix="attach-", dir=generated) as scratch:
    scope = Path(scratch)
    gate, ready, release = scope / "gate", scope / "ready", scope / "release"
    subprocess.run([actor, "--init", gate], check=True, capture_output=True)
    env = dict(base, SEMIO_HOST_CAPACITY_DIRECTORY=str(gate), SEMIO_HOST_CAPACITY_PRIORITY="interactive",
               SEMIO_ATTACHMENT_PROOF_READY=str(ready), SEMIO_ATTACHMENT_PROOF_RELEASE=str(release),
               SEMIO_TOOL_REPO=str(binary), SEMIO_SCHEDULER_DIRECTORY=str(scope / "scheduler"),
               SEMIO_AGENT_SESSION_DIRECTORY=str(scope / "sessions"))
    command = [str(binary), "--repo", str(workspace), "--lang=en"]
    run = [*command, "capacity", "run", "--memory=256", "--cpu=1", "--",
           *command, "tools", "exec", "--light", "bun", "--"]
    exercise = str(ticket / "verify-native-attachments.ts")
    roots, root_facts = [], []
    exclusivity = {}
    with (scope / "stdout").open("w+b") as output, (scope / "stderr").open("w+b") as errors:
        public = None
        try:
            for index in range(3 if exclusive else 2):
                args = [sys.executable, __file__, "--footprint"]
                if exclusive and index == 0:
                    args.append("--branch")
                child = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=base, text=True)
                roots.append(child)
                facts = json.loads(child.stdout.readline())
                assert facts["pid"] == child.pid
                root_facts.append(facts)
            public = subprocess.Popen([*run, exercise, *(str(child.pid) for child in roots[:2])],
                                      env=env, cwd=scope, stdout=output, stderr=errors)
            deadline = time.monotonic() + 45
            while not ready.is_file() and public.poll() is None and time.monotonic() < deadline:
                time.sleep(.05)
            assert ready.is_file(), (public.poll(), (scope / "stderr").read_text())
            receipt = json.loads(ready.read_text())
            outsider = subprocess.run([binary, "--attach-capacity-process-v1", str(roots[0].pid)],
                                      env=dict(env, SEMIO_HOST_CAPACITY_GRANT=receipt["id"]), capture_output=True, timeout=10)
            assert outsider.returncode == 1, (outsider.returncode, outsider.stderr)
            if exclusive:
                command = [*run, exercise, str(roots[0].pid), str(root_facts[0]["leaf"]),
                           str(receipt["holder"]), str(roots[2].pid)]
                compete = subprocess.run(command, env=dict(env, SEMIO_ATTACHMENT_PROOF_COMPETE="yes"),
                                         cwd=scope, capture_output=True, text=True, timeout=30)
                assert compete.returncode == 0, (compete.returncode, compete.stdout, compete.stderr)
                exclusivity = json.loads(compete.stdout)
                advertised = {**env, "SEMIO_ATTACHMENT_PROOF_COMPETE": "yes"}
                nested_request = {"command": command, "environment": advertised, "directory": str(scope)}
                roots[0].stdin.write(json.dumps(nested_request) + "\n")
                roots[0].stdin.flush()
                nested = json.loads(roots[0].stdout.readline())
                assert nested["code"] != 0 and "An attached process tree overlaps the requested grant holder" in nested["stderr"], nested
                exclusivity["overlappingLaterHolderRejected"] = True
            roots[1].stdin.close()
            roots[1].wait(timeout=10)
            release.touch()
            code = public.wait(timeout=35)
            assert code == 0, (code, (scope / "stdout").read_text(), (scope / "stderr").read_text())
            rows = [json.loads(line) for line in (scope / "stdout").read_text().splitlines() if line.startswith("{")]
            assert len(rows) == 1, rows
            assert not list((gate / "grants").iterdir()), list((gate / "grants").iterdir())
            assert not list((gate / "queue").iterdir()), list((gate / "queue").iterdir())
            print(json.dumps({**rows[0], **exclusivity, "outsiderRejected": True, "grantRetired": True}))
        finally:
            if public is not None and public.poll() is None:
                public.terminate()
                try:
                    public.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    public.kill()
                    public.wait(timeout=5)
            for child in roots:
                if not child.stdin.closed:
                    child.stdin.close()
                if child.poll() is None:
                    try:
                        child.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        child.terminate()
                        child.wait(timeout=10)
