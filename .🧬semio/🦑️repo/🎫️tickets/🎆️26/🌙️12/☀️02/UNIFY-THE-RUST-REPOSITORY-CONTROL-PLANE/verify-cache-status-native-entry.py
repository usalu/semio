"""🦀️ Verify the public cache inventory when the credentialed transport implementation is absent."""
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
checkout = Path.cwd()
status = next(checkout.glob("🧰️framework/*/🦑️repo/*/*/🏗️build/🌐️remote-cache/📊️status"))
fixture = json.loads((status / "🧪️tests/🔣️cases.json").read_bytes())["localInventory"]
helper = (status / "🟦️.ts").relative_to(checkout)
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as temporary:
    root = Path(temporary)
    (root / "package.json").write_text('{"workspaces":[]}')
    (root / "📋️project.json").write_text("{}")
    branch = Path(helper.parts[0])
    for part in helper.parts[1:]:
        (root / branch).mkdir()
        for sibling in (checkout / branch).iterdir():
            if sibling.name != part:
                (root / branch / sibling.name).symlink_to(sibling, target_is_directory=sibling.is_dir())
        branch /= part
    policy = status.parent.parent / "🔣️policy.json"
    private_policy = root / policy.relative_to(checkout)
    assert private_policy.is_symlink()
    private_policy.unlink()
    private_policy.write_bytes(policy.read_bytes())
    store = root / "store"
    for name, body in fixture["files"].items():
        target = store / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(body.encode())
    with sqlite3.connect(":memory:") as db:
        entries, size = db.execute("select count(*),sum(length(cast(value as blob))) from json_each(?)", (json.dumps(fixture["files"]),)).fetchone()
    env = {k:v for k,v in os.environ.items() if not k.startswith(("SEMIO_FLEET_", "SEMIO_REMOTE_CACHE_", "SEMIO_MACHINE_STATE_"))}
    env.update(SEMIO_WORKSPACE_ROOT=str(root), REPO_ROOT=str(root), SEMIO_REPO_PROFILE="json", SEMIO_LANGUAGE="en", SEMIO_MACHINE_STATE_DIRECTORY=str(root/"machine"))
    for language in ("en", "de"):
        env["SEMIO_LANGUAGE"] = language
        result = subprocess.run([sys.argv[1],"--repo",root,"remote-cache","status","--directory","store"],cwd=root,env=env,capture_output=True,text=True,timeout=45)
        print("exit",result.returncode,"native", "remote-cache.local-only" in result.stderr,"language",language,flush=True)
        assert result.returncode == 0 and "remote-cache.local-only" in result.stderr, result.stderr[:400]+" ... "+result.stderr[-650:]
        output = json.loads(result.stdout)
        assert output["configured"] is False
        assert (output["store"]["entries"],output["store"]["bytes"]) == (entries,size)
        assert output["store"]["directory"] == str(store)
        print("SQLite agrees with the native public inventory",entries,size,language)
    env["SEMIO_LANGUAGE"] = "en"
    env["SEMIO_REMOTE_CACHE_ENDPOINT"] = "http://127.0.0.1:1"
    required = subprocess.run([sys.argv[1],"--repo",root,"remote-cache","status","--directory","store"],cwd=root,env=env,capture_output=True,text=True,timeout=45)
    assert required.returncode == 2, required.stderr[-1000:]
    assert "Remote-cache observation helper is unavailable" in required.stderr
    assert "source.capture" not in required.stderr
    print("Configured cache reported the missing transport directly")

