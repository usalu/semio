"""🌱️ Checks public Rust workspace planning against a physical local package and the real pinned runtime."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import signal

ticket = Path(__file__).resolve().parent
checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
gate = Path(sys.argv[1]).absolute()
cases = [("en", False), ("de", False), ("en", True)]
rows = []
for language, duplicate in cases:
    with tempfile.TemporaryDirectory(prefix="plan-", dir=os.environ.get("SEMIO_TEST_ARTIFACT_DIR", generated)) as work:
        root = Path(work)
        framework = next(checkout.glob("🧰*framework"))
        (root / framework.name).symlink_to(framework, target_is_directory=True)
        (root / "📋️project.json").write_text("{}")
        (root / "package.json").write_text(json.dumps({"workspaces":["a","b"]}))
        for directory, name in [("a","@local/first"),("b","@local/first" if duplicate else "@local/second")]:
            package = root / directory
            package.mkdir()
            (package / "package.json").write_text(json.dumps({"name":name,"type":"module","exports":"./index.js"}))
            (package / "index.js").write_text("export default " + json.dumps(name) + ";")
        script = root / "test.ts"
        script.write_text('import first from "@local/first"; import second from "@local/second";console.log(JSON.stringify([first,second,...process.argv.slice(2)]));')
        env = dict(os.environ, SEMIO_WORKSPACE_ROOT=str(root), REPO_ROOT=str(root),
                   SEMIO_LANGUAGE=language, CARGO_NET_OFFLINE="true", SEMIO_FLEET_FETCH="off")
        command = [gate,"--repo",root,script,"two words",""]
        with subprocess.Popen(command,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,start_new_session=True) as child:
            try:
                stdout, stderr = child.communicate(timeout=6)
            except subprocess.TimeoutExpired:
                diagnostics = generated / "cold-planning-blocked.sample"
                if sys.platform == "darwin": subprocess.run(["sample",str(child.pid),"0.3","-file",str(diagnostics)],capture_output=True,timeout=5)
                if os.name == "nt":
                    subprocess.run(["taskkill","/PID",str(child.pid),"/T","/F"],capture_output=True,timeout=5)
                else:
                    os.killpg(child.pid, signal.SIGKILL)
                child.communicate()
                raise
            result = subprocess.CompletedProcess(command,child.returncode,stdout,stderr)
        endpoint = root / "node_modules"
        valid = (result.returncode != 0 and not endpoint.exists() and not result.stdout and "duplicate" in result.stderr) if duplicate else (
            result.returncode == 0 and json.loads(result.stdout) == ["@local/first","@local/second","two words",""]
            and (endpoint / "@local/first").samefile(root / "a") and (endpoint / "@local/second").samefile(root / "b"))
        rows.append(dict(language=language,duplicate=duplicate,status=result.returncode,matched=valid,stderr=result.stderr[:220]))
print(rows)
(generated / "cold-workspace-public.json").write_text(json.dumps(rows,ensure_ascii=False,indent=2))
assert all(row["matched"] for row in rows)
