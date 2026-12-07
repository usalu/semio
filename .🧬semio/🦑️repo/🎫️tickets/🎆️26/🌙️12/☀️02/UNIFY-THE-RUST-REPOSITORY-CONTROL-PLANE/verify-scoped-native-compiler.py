"""🦀 Compile a real fixture through a public fixed native capacity run and managed broker."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
workspace = Path.cwd()
actor = generated / "capacity-lock-actor"
assert hashlib.sha256(actor.read_bytes()).hexdigest() == "4b16b88508e3d4bbed9461ea767915b9b6c2b8d0fb6b7480fd2d104798d7ccb9"
repo, bun, wrapper, rustc = map(Path, sys.argv[1:])
assert hashlib.sha256(wrapper.read_bytes()).hexdigest() == "a4992ed92605570c718fe1c99784a85a50024cc16a526fe6ffa9057df10090a2"
base = {key: value for key, value in os.environ.items()
        if not key.startswith(("SEMIO_HOST_CAPACITY_", "SEMIO_AGENT_SESSION")) and
        key not in {"SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID", "SEMIO_SCHEDULED_JOB", "SEMIO_TOOL_REPO", "SEMIO_REPO_BINARY"}}
receipt = []
only = os.environ.get("SCOPED_PROOF_ONLY")
assert only is None or only == "revoke"
cases = (("en", "revoke"),) if only else (("en", "compile"), ("de", "compile"), ("en", "revoke"))
with tempfile.TemporaryDirectory(prefix="scoped-compile-", dir=generated) as scratch:
    for language, mode in cases:
        work = Path(scratch) / (language + "-" + mode)
        work.mkdir()
        store = work / "gate"
        subprocess.run([actor, "--init", store], check=True, capture_output=True)
        (work / "unit.rs").write_text('fn main() { println!("scoped witness"); }\n')
        shim = work / "rustc-shim"
        shim.write_text("#!" + sys.executable + "\n" + """import os, pathlib, sys, time
pathlib.Path("compiler.pid").write_text(str(os.getpid()))
deadline = time.monotonic() + 10
while not pathlib.Path("continue").exists():
    if time.monotonic() > deadline:
        sys.exit(75)
    time.sleep(0.01)
os.execv(os.environ["SCOPED_PROOF_RUSTC"], [os.environ["SCOPED_PROOF_RUSTC"], *sys.argv[1:]])
""")
        if mode == "revoke":
            os.mkfifo(work / "source.fifo")
            shim.write_text("#!" + sys.executable + "\n" + """import json, os, pathlib, subprocess, sys
descendant = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(120)"])
pathlib.Path("compiler.pid").write_text(str(os.getpid()))
pathlib.Path("pids.tmp").write_text(json.dumps([os.getpid(), descendant.pid]))
pathlib.Path("pids.tmp").replace("pids.json")
os.execv(os.environ["SCOPED_PROOF_RUSTC"], [os.environ["SCOPED_PROOF_RUSTC"], *sys.argv[1:-1], "source.fifo"])
""")
        shim.chmod(0o700)
        profile = work / "profile.ndjson"
        env = dict(base, NODE_ENV="test", SEMIO_HOST_CAPACITY_DIRECTORY=str(store),
                   SEMIO_HOST_CAPACITY_PRIORITY="interactive", SEMIO_TOOL_REPO=str(repo),
                   SEMIO_SCHEDULER_DIRECTORY=str(store / "scheduler"), SEMIO_AGENT_SESSION_DIRECTORY=str(store / "sessions"),
                   SCOPED_PROOF_RUSTC=str(rustc), SCOPED_PROOF_PYTHON=sys.executable, SEMIO_PROFILE=str(profile))
        command = [str(repo), "--repo", str(workspace), "--lang=" + language, "capacity", "run",
                   "--memory=768", "--cpu=1", "--operation=command", "--", str(bun),
                   str(ticket / "verify-scoped-native-compiler.ts"), str(wrapper), str(shim), str(work), language, mode]
        with (work / "public.stdout").open("w+") as stdout, (work / "public.stderr").open("w+") as stderr:
            process = subprocess.Popen(command, cwd=workspace, env=env, stdout=stdout, stderr=stderr)
            try:
                issued = work / "issued.json"
                deadline = time.monotonic() + 45
                while not issued.exists() and process.poll() is None and time.monotonic() < deadline:
                    time.sleep(0.01)
                if issued.exists():
                    credentials = json.loads(issued.read_bytes())
                    sibling = subprocess.Popen([repo, "--hold-capacity-growth-v1", "other-request", "16", "0"],
                                               cwd=workspace, env=dict(env, SEMIO_HOST_CAPACITY_GRANT=credentials["id"],
                                                   SEMIO_HOST_CAPACITY_PLAN=credentials["plan"]), stdin=subprocess.PIPE,
                                               stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
                    try:
                        rejected = sibling.wait(timeout=5)
                        sibling_out, sibling_err = sibling.stdout.read(), sibling.stderr.read()
                    finally:
                        sibling.stdin.close()
                        if sibling.poll() is None:
                            sibling.terminate()
                            sibling.wait(timeout=5)
                    assert rejected == 2 and not sibling_out, (sibling_out, sibling_err)
                    assert "Capacity growth / Kapazitätserweiterung" in sibling_err
                    assert [row.stem for row in (store / "grants").glob("*.json")] == [credentials["id"]]
                    (work / "sibling-checked").touch()
                status = process.wait(timeout=45)
            finally:
                if process.poll() is None:
                    process.terminate()
                    process.wait(timeout=5)
            stdout.seek(0)
            stderr.seek(0)
            public_out, public_err = stdout.read(), stderr.read()
        assert not status and issued.exists(), (status, public_out, public_err[-8000:])
        row = json.loads(public_out)
        row["siblingRefused"] = True
        artifact = None
        if mode == "compile":
            output = subprocess.run(row["output"], cwd=work, capture_output=True, check=True, text=True, timeout=5)
            assert output.stdout == "scoped witness\n"
            artifact = hashlib.sha256(Path(row["output"]).read_bytes()).hexdigest()
        else:
            assert row["revoked"] and len(row["reaped"]) == 2 and row["output"] is None, row
        assert not list((store / "grants").iterdir()), row
        assert not list((store / "queue").iterdir()), row
        journal = store / "scheduler/log.ndjson"
        submitted = [row for row in map(json.loads, journal.read_text().splitlines()) if row["e"]["type"] == "submitted"]
        assert len(submitted) == 1, submitted
        row.update(schedulerSubmissions=len(submitted), compilerSha256=hashlib.sha256(rustc.read_bytes()).hexdigest(),
                   artifactSha256=artifact,
                   repoSha256=hashlib.sha256(repo.read_bytes()).hexdigest(),
                   diagnostics=public_err[-10000:])
        receipt.append(row)
(generated / "routes" / ("scoped-native-compiler-revoke.json" if only else "scoped-native-compiler.json")).write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n")
print(json.dumps(receipt, ensure_ascii=False))
