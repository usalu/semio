"""⌨️ Exercise the sealed dashboard and a real local public tools child through a relay."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
origin = Path.cwd()
cut = "706d83b4acab"
source = origin / ".cache/s" / cut
release = json.loads((routes / (cut + "-macos-private-subject.json")).read_bytes())
dashboard = json.loads((routes / (cut + "-dashboard-local-subject.json")).read_bytes())
assert dashboard["source"] == release["source"] and dashboard["cut"] == release["cut"]
repo = Path(release["binary"])
actor = Path(dashboard["binary"])
driver_receipt = routes / "706d-dashboard-relay-driver.json"
compiled = json.loads(driver_receipt.read_bytes())
assert compiled["sourceDigest"] == release["cut"]
driver = Path(compiled["driver"])
assert driver == generated / "dashboard-706d-reconnect"
body = ticket / "dashboard-local-probe.py"
case_file = ticket / "dashboard-local-replay-cases.json"
case = json.loads(case_file.read_bytes())
artifact = routes / (cut + "-dashboard-local-tool-result-" + sys.argv[1])
assert len(sys.argv) == 2 and re.fullmatch(r"[a-z0-9-]+", sys.argv[1])
artifact.mkdir(exist_ok=False)


def sha(path):
    """🔏️ Hash the physical executed fixture, runtime and build subjects."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


policy = {}
for pattern in ("🧰*/🛍*/🦑*/🔨*/🚀*/🗂*/🔣*json", "🧰*/🛍*/🦑*/🔨*/📚*/🏗*/🔣*policy.json"):
    path, = source.glob(pattern)
    relative = path.relative_to(source)
    assert sha(path) == sha(origin / relative)
    policy[str(relative)] = sha(path)
subjects = {repo: release["sha256"], actor: dashboard["sha256"], driver: compiled["sha256"]}
fixture = {body: sha(body), case_file: sha(case_file), Path(__file__): sha(Path(__file__)),
           driver_receipt: sha(driver_receipt), **{Path(path): value for path, value in compiled["inputs"].items()}}
assert all(sha(path) == expected for path, expected in {**subjects, **fixture}.items())
env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_")}
env.update(SEMIO_RUNTIME_CACHE=str(Path.home() / "Library/Caches/semio/runtimes"),
           SEMIO_OFFLOAD="never", SEMIO_REPO_PROFILE="1", SEMIO_REPO_CHANGES="off",
           SEMIO_TEST_ARTIFACT_DIR=str(artifact))
literal = ["space separated", "--lang=de", "", "ß"]


def gone(pid):
    """🪦️ Observe absence of an actual descendant after cancellation."""
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return True
    return False


with TemporaryDirectory(dir="/Volumes/semio-input-proof/n", prefix="dl-") as directory:
    root = Path(directory)
    (root / "package.json").write_text('{"name":"watch-fixture","private":true}')
    (root / ".git").mkdir()
    for path, expected in policy.items():
        target = root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes((source / path).read_bytes())
        assert sha(target) == expected
    env.update(SEMIO_DASHBOARD_RUNTIME_DIR=str(root / "d"), SEMIO_DASHBOARD_CONFIG=str(root / "p.jsonl"),
               SEMIO_REAL_TASK_ROOT=str(root), SEMIO_PROOF_DASHBOARD=str(actor), SEMIO_WORKSPACE_ROOT=str(root))
    snap = lambda: json.loads(call("tasks", "--json").stdout)
    command = [str(repo), "--repo", str(origin), "--lang=en", "tools", "exec", "--light", "python", "--", str(body), *literal]
    record = {"name":"watch-fixture", "root":".", "targets":{},
              "metadata":{"semio":{"dashboard":{"tools":[{"id":"captured-run","verb":"run","command":command}]}}}}
    manifest = root / "📋️project.json"
    manifest.write_text(json.dumps(record, ensure_ascii=False))
    trace = root / "probe.jsonl"

    def call(*args, check=True):
        """🎛️ Ask the directly executed standalone dashboard for an owned operation."""
        return subprocess.run([actor, *args, "--root", root], cwd=root, env=env, capture_output=True, timeout=30, check=check)

    def state(sessions):
        """🔁️ Read the same raw streams and terminal receipts in each daemon phase."""
        return {"receipts": sorted(snap(), key=lambda row: row["session"]),
                "logs": [call("logs", key, "--raw").stdout.decode() for key in sessions]}

    def daemon_pid():
        """🌀️ Observe the serving endpoint's actual process identity."""
        status = call("daemon", "status").stdout.decode()
        match = re.search(r"\bpid (\d+)", status)
        return int(match[1]) if match else None

    journey = []
    sessions = []
    try:
        completed = subprocess.run([*command[:-len(literal)], "--once"], cwd=root, env=env,
                                   capture_output=True, timeout=30, check=True)
        assert completed.stdout.strip()==b"body stdout tools:probe" and b"tools::try_light_exec" in completed.stderr
        (artifact / "direct-positive.log").write_bytes(completed.stdout + completed.stderr)
        choices = json.loads(call("commands", "captured-run", "--json").stdout)
        assert [row["id"] for row in choices] == [case["command"]]
        for locale in case["languages"]:
            env.update(SEMIO_REAL_TASK_LANGUAGE=locale, SEMIO_LANGUAGE=locale)
            env["SEMIO_TEST_ARTIFACT_DIR"] = str(artifact)
            interrupted = subprocess.run([driver,"--exact","integrated_reconnect","--nocapture"], cwd=root,
                                         env=env, capture_output=True, timeout=200)
            (artifact / f"{locale}-driver.log").write_bytes(interrupted.stdout + interrupted.stderr)
            assert interrupted.returncode == 0, interrupted.stdout + interrupted.stderr
            relay_socket = root / "p"
            assert relay_socket.is_socket()
            relay_socket.unlink()
            ended = [row for row in snap() if row["session"] not in sessions]
            assert len(ended) == 1
            task = ended[0]
            assert (task["commandId"],task["status"],task["code"]) == (case["command"],"exited",130)
            bodies = [json.loads(line) for line in trace.read_text().splitlines()]
            assert len(bodies) == len(sessions) + 1
            observed = bodies[-1]
            assert observed["cwd"] == str(root) and observed["args"] == literal
            sessions.append(task["session"])
            time.sleep(21)
            assert gone(observed["parent"]) and gone(observed["child"]) and not (root / "probe.late").exists()
            journey.append({"language":locale,"receipt":task,"pids":{"parent":observed["parent"],"child":observed["child"]},
                            "trace":[observed]})
        online = state(sessions)
        assert len(online["receipts"]) == len(sessions)
        for log in online["logs"]:
            assert log.count("real child ready for cancellation")==1 and log.count("body stdout tools:probe")==1
            assert "tools::try_light_exec" in log and "door.runtime" not in log
        before_pid = daemon_pid()
        assert before_pid
        call("daemon", "stop")
        assert daemon_pid() is None
        offline = state(sessions)
        assert offline == online and daemon_pid() is None
        call("daemon", "start")
        after_pid = daemon_pid()
        assert after_pid and after_pid != before_pid
        restarted = state(sessions)
        assert restarted == online
    finally:
        call("daemon","stop",check=False)

assert all(sha(path) == expected for path, expected in {**subjects, **fixture}.items())
assert all(sha(origin / path)==expected and sha(source / path)==expected for path,expected in policy.items())
(artifact / "replay.json").write_text(json.dumps({"scope":"local-tool","sourceDigest":release["cut"],"journey":journey,
        "online":online,"offline":offline,"restarted":restarted,"daemonPids":[before_pid,None,after_pid]}, ensure_ascii=False, indent=2))
(artifact / "receipt.json").write_text(json.dumps({"exit":0,"cut":release["cut"],"scope":"local-tool","policy":policy,
        "subjects":{str(path):value for path,value in subjects.items()},"fixtureInputs":{str(path):value for path,value in fixture.items()}},
        ensure_ascii=False, indent=2))
print(artifact, flush=True)
