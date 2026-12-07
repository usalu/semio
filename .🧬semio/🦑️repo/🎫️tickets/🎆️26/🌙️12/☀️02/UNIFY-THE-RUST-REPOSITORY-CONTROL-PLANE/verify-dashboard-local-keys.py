"""⌨️ Verify the release dashboard's positive and genuinely queued keyboard tasks."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
checkout = Path.cwd()
cut = "706d83b4acab"
repo_subject = json.loads((routes / (cut + "-macos-private-subject.json")).read_bytes())
dashboard_subject = json.loads((routes / (cut + "-dashboard-local-subject.json")).read_bytes())
assert repo_subject["source"] == dashboard_subject["source"]
assert repo_subject["cut"] == dashboard_subject["cut"]
repo = Path(repo_subject["binary"])
dashboard = Path(dashboard_subject["binary"])
probe = ticket / "dashboard-local-probe.py"
assert sys.argv[1:] in (["positive"], ["queued"], ["queued", "--native-pty"])
mode = sys.argv[1]
native = sys.argv[2:] == ["--native-pty"]
artifact = routes / ("706d-dashboard-" + ("native-keys-" if native else "sealed-keys-") + mode)
artifact.mkdir()


def digest(path):
    """🔏️ Witness the exact source and executable inputs."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


subjects = {
    repo: repo_subject["sha256"],
    dashboard: dashboard_subject["sha256"],
    probe: digest(probe),
    Path(__file__): digest(Path(__file__)),
}
if native:
    driver = ticket / "dashboard-queue-native-pty.py"
    driver_command = [sys.executable, driver]
    subjects.update({driver: digest(driver), Path(sys.executable): digest(Path(sys.executable))})
else:
    driver_receipt = routes / "706d-dashboard-relay-driver.json"
    compiled = json.loads(driver_receipt.read_bytes())
    assert compiled["sourceDigest"] == repo_subject["cut"]
    driver = Path(compiled["keys"]["driver"])
    assert driver == generated / "dashboard-706d-keys"
    driver_command = [driver]
    subjects.update({driver: compiled["keys"]["sha256"], driver_receipt: digest(driver_receipt),
                     **{Path(path): value for path, value in compiled["inputs"].items()}})
source = Path(dashboard_subject["root"])
policy, = source.glob("🧰*/🛍*/🦑*/🔨*/📚*/🏗*/🔣*policy.json")
subjects[policy] = digest(policy)
assert all(digest(path) == expected for path, expected in subjects.items())
env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_")}
env.update(SEMIO_RUNTIME_CACHE=str(Path.home() / "Library/Caches/semio/runtimes"),
           SEMIO_OFFLOAD="never", SEMIO_REPO_PROFILE="1", SEMIO_REPO_CHANGES="off",
           SEMIO_TEST_ARTIFACT_DIR=str(artifact), SEMIO_PROOF_TASK_WAIT_SECONDS="45",
           SEMIO_PROOF_TASK_OUTPUT="body stdout tools:probe")
if mode == "queued":
    env["SEMIO_PROOF_CANCEL_QUEUED"] = "1"
records = []
for locale in ("en", "de"):
    queue_marker = {"en": "Queued in the scheduler at position", "de": "Wartet in der Warteschlange des Planers auf Position"}
    env["SEMIO_PROOF_QUEUE_OUTPUT"] = queue_marker[locale]
    with TemporaryDirectory(prefix="dk-", dir=generated) as directory:
        root = Path(directory)
        (root / "package.json").write_text('{"name":"watch-fixture","private":true}')
        (root / ".git").mkdir()
        destination = root / policy.relative_to(source)
        destination.parent.mkdir(parents=True)
        destination.write_bytes(policy.read_bytes())
        assert digest(destination) == subjects[policy]
        env.update(SEMIO_LANGUAGE=locale, SEMIO_DASHBOARD_RUNTIME_DIR=str(root / "d"),
                   SEMIO_DASHBOARD_CONFIG=str(root / "p.jsonl"))
        base = [str(repo), "--repo", str(checkout), "--lang=" + locale]
        command = [*base, "tools", "exec", "--light", "python", "--", str(probe), "--once"]
        if mode == "queued":
            command = [*base, "capacity", "run", "--memory=7168", "--jobs=1", "--", *command]
        manifest = {"name": "watch-fixture", "root": ".", "targets": {},
                    "metadata": {"semio": {"dashboard": {"tools": [
                        {"id": "captured-run", "verb": "run", "command": command}
                    ]}}}}
        (root / "📋️project.json").write_text(json.dumps(manifest, ensure_ascii=False))

        def control(*args):
            """🎛️ Inspect the private standalone daemon's published state."""
            return subprocess.run([dashboard, *args, "--root", root], cwd=root,
                                  env=env, capture_output=True, timeout=20)

        try:
            listing = control("commands", "captured-run", "--json")
            listing.check_returncode()
            assert [row["id"] for row in json.loads(listing.stdout)] == ["tool:watch-fixture/captured-run"]
            result = subprocess.run([*driver_command, dashboard, root, locale], cwd=root, env=env,
                                    capture_output=True, timeout=160)
            (artifact / (locale + "-driver.log")).write_bytes(result.stdout + result.stderr)
            state = control("tasks", "--json")
            state.check_returncode()
            (artifact / (locale + "-tasks.json")).write_bytes(state.stdout)
            rows = json.loads(state.stdout)
            if len(rows) == 1:
                task, = rows
                log = control("logs", task["session"], "--raw")
                log.check_returncode()
                (artifact / (locale + "-task.log")).write_bytes(log.stdout)
            assert result.returncode == 0, (locale, result.stdout + result.stderr)
            assert len(rows) == 1 and task["commandId"] == "tool:watch-fixture/captured-run", rows
            records.append({"locale": locale, "task": task, "log": log.stdout.decode()})
        finally:
            state = control("tasks", "--json")
            if state.returncode == 0:
                for task in json.loads(state.stdout):
                    if task["status"] in {"pending", "running", "stopping"}:
                        control("stop", task["session"])
            control("daemon", "stop").check_returncode()

db = sqlite3.connect(":memory:")
rows = db.execute("""
select value ->> '$.locale', value ->> '$.task.session', value ->> '$.task.status',
       value ->> '$.task.code', instr(value ->> '$.log', 'body stdout tools:probe') > 0,
       instr(value ->> '$.log', '[capacity] waiting') > 0
         or instr(value ->> '$.log', '[capacity] warte') > 0
         or instr(value ->> '$.log', 'Queued in the scheduler at position') > 0
         or instr(value ->> '$.log', 'Wartet in der Warteschlange des Planers auf Position') > 0
from json_each(?) order by key
""", (json.dumps(records),)).fetchall()
assert [row[0] for row in rows] == ["en", "de"]
assert len({session for _, session, *_ in rows if session}) == 2
expected = ("exited", 130, 0, 1) if mode == "queued" else ("exited", 0, 1, 0)
assert all(tuple(row[2:]) == expected for row in rows), rows
assert all(digest(path) == expected for path, expected in subjects.items())
receipt = {"mode": mode, "nativePty": native, "source": repo_subject["cut"], "records": records,
           "subjects": {str(path): expected for path, expected in subjects.items()}}
(artifact / "receipt.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2))
print(json.dumps({"mode": mode, "source": repo_subject["cut"], "observations": rows}))
