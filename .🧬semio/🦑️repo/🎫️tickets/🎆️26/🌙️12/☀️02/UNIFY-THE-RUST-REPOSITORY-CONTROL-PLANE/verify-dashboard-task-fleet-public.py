"""🧪 Exercise keyboard task ownership and live Fleet observations with an actual Repo command."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
workspace = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
law = json.loads((ticket / "dashboard-task-fleet-public.json").read_bytes())
route = os.environ.get("SEMIO_QUALIFICATION_TASK_ROUTE", "native")
assert route in {"native", "retained"}


def digest(path):
    value = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def body():
    address = Path("body.json")
    with address.open("x", encoding="utf-8") as receipt:
        json.dump({"pid": os.getpid(), "cwd": os.getcwd(), "argv": sys.argv[2:]}, receipt)
    print(law["started"], flush=True)
    try:
        time.sleep(2 * law["deadlineSeconds"])
    except KeyboardInterrupt:
        return law["exit"]
    print(law["completed"], flush=True)
    return 99


def driver(subject):
    dependencies = generated / "entry/debug/deps"
    suffix = ".exe" if os.name == "nt" else ""
    output = generated / f"dashboard-task-fleet-pty-{subject[:12]}{suffix}"
    rustc = Path(os.environ["SEMIO_CROSS_CARGO"]).with_name("rustc.exe" if os.name == "nt" else "rustc")
    args = [str(rustc), "--edition=2021", "-A", "dead_code", "-L", "dependency=" + str(dependencies)]
    for crate in ("portable_pty", "vt100", "serde_json"):
        library = max(dependencies.glob("lib" + crate + "-*.rlib"), key=lambda p: p.stat().st_mtime)
        args.extend(("--extern", crate + "=" + str(library)))
    subprocess.run(args + [str(ticket / "dashboard-task-fleet-pty.rs"), "-o", str(output)], check=True)
    return output


def local_child_gone(pid):
    if os.name == "nt":
        import ctypes
        from ctypes import wintypes
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel.OpenProcess.restype = wintypes.HANDLE
        kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
        kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        handle = kernel.OpenProcess(0x00100000, False, pid)
        if not handle:
            return ctypes.get_last_error() == 87
        try:
            return kernel.WaitForSingleObject(handle, 4000) == 0
        finally:
            kernel.CloseHandle(handle)
    until = time.monotonic() + 4
    while time.monotonic() < until:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return True
        time.sleep(0.025)
    return False


def journey(repo, dashboard, pty, root, locale, receipt):
    env = dict(os.environ, SEMIO_DASHBOARD_INSTANCE="", SEMIO_LANGUAGE=locale,
               SEMIO_DASHBOARD_RUNTIME_DIR=str(root / "d"), SEMIO_DASHBOARD_CONFIG=str(root / "p.jsonl"),
               SEMIO_FLEET_STORE_ROOT=str(root / "s"), SEMIO_MACHINE_STATE_DIRECTORY=str(root / "m"),
               SEMIO_TEST_ARTIFACT_DIR=str(receipt), SEMIO_REPO_PROFILE="1", SEMIO_WORKSPACE_ROOT=str(root))
    for key in ("SEMIO_APPEARANCE", "SEMIO_DASHBOARD_PREFIX", "SEMIO_DASHBOARD_LAYOUT",
                "SEMIO_DASHBOARD_RENDERER", "SEMIO_SCRIPT_PROCESS_INVOCATION"):
        env.pop(key, None)
    root.joinpath(".git").mkdir()
    policy, = workspace.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/🔣*policy.json")
    target = root / policy.relative_to(workspace)
    assert len(str(target).encode("utf-16-le")) // 2 <= 256, target
    target.parent.mkdir(parents=True)
    target.write_bytes(policy.read_bytes())
    root.joinpath("package.json").write_text('{"name":"fleet-public-probe","private":true}')
    command = [str(repo), "--repo", str(workspace), "--lang=" + locale, "tools", "exec", "--light",
               "python", "--", str(Path(__file__).resolve()), "--body", *law["arguments"]]
    name = "fleet-public-probe"
    tool = law["tool"]
    root.joinpath("📋️project.json").write_text(json.dumps({
        "name": name, "root": ".", "targets": {},
        "metadata": {"semio": {"dashboard": {"tools": [{"id": tool, "verb": "run", "command": command}]}}},
    }), encoding="utf-8")
    receipt.mkdir(exist_ok=True)

    def call(*args, check=True):
        return subprocess.run([str(dashboard), *args, "--root", str(root)], cwd=root, env=env,
                              capture_output=True, check=check, timeout=10)

    expected_id = f"tool:{name}/{tool}"
    try:
        choices = json.loads(call("commands", tool, "--json").stdout)
        assert [row["id"] for row in choices] == [expected_id], choices
        with (receipt / "pty.stdout").open("wb") as out, (receipt / "pty.stderr").open("wb") as err:
            subprocess.run([str(pty), str(dashboard), str(root), locale], cwd=root, env=env, stdout=out,
                           stderr=err, timeout=55, check=True)
        task_rows = json.loads(call("tasks", "--json").stdout)
        (receipt / "tasks.json").write_text(json.dumps(task_rows, ensure_ascii=False, indent=2))
        assert len(task_rows) == 1, task_rows
        task = task_rows[0]
        log = call("logs", task["session"], "--raw").stdout
        (receipt / "task.log").write_bytes(log)
        body = (root / "body.json").read_bytes()
        (receipt / "child.json").write_bytes(body)
        evidence = json.loads(body)
        assert task["commandId"] == expected_id and task["status"] == "exited" and task["code"] == law["exit"], task
        assert evidence["argv"] == law["arguments"] and Path(evidence["cwd"]).resolve() == root, evidence
        assert log.count(law["started"].encode()) == 1, log
        assert law["completed"].encode() not in log, log
        if route == "native":
            assert b"cli.native.served" in log and b"tools::try_light_exec" in log and b"door.runtime" not in log, log
        else:
            assert b"door.runtime" in log and b"cli.native.served" not in log, log
            assert b"Internal error" not in log and b"Interner Fehler" not in log, log
        assert local_child_gone(evidence["pid"]), evidence
        return dict(json.loads((receipt / "pty.stdout").read_bytes()), **{"task": task, "child": evidence})
    finally:
        stopped = call("daemon", "stop", check=False)
        (receipt / "daemon-stop.json").write_text(json.dumps({"exit": stopped.returncode,
            "stdout": stopped.stdout.decode(errors="replace"), "stderr": stopped.stderr.decode(errors="replace")}))
        if sys.exc_info()[0] is None:
            assert stopped.returncode == 0, stopped.stderr


if sys.argv[1:] and sys.argv[1] == "--body":
    sys.exit(body())
repo, dashboard, repo_sha, dashboard_sha = sys.argv[1:]
repo, dashboard = (Path(f).resolve(strict=True) for f in (repo, dashboard))
assert digest(repo) == repo_sha and digest(dashboard) == dashboard_sha
pty = driver(repo_sha)
evidence_dir = generated / "routes" / "dashboard-public-task-fleet"
evidence_dir.mkdir(exist_ok=True)
run = Path(tempfile.mkdtemp(prefix="p-", dir=evidence_dir))
print(run, flush=True)
results = {}
failures = {}
for locale in law["locales"]:
    with tempfile.TemporaryDirectory(prefix="dt-", dir=generated) as directory:
        try:
            results[locale] = journey(repo, dashboard, pty, Path(directory).resolve(), locale, run / locale)
            print(locale, json.dumps(results[locale], ensure_ascii=False), flush=True)
        except (AssertionError, OSError, subprocess.SubprocessError) as failure:
            failures[locale] = str(failure)
            print(locale, failures[locale], flush=True)
assert digest(repo) == repo_sha and digest(dashboard) == dashboard_sha
(run / "result.json").write_text(json.dumps({"repoSha256": repo_sha, "dashboardSha256": dashboard_sha,
    "ptySha256": digest(pty), "lawSha256": digest(ticket / "dashboard-task-fleet-public.json"),
    "route": route, "locales": results, "failures": failures}, ensure_ascii=False, indent=2))
sys.exit(bool(failures))
