"""🧰 Exercise registered native commands with a physically empty runtime store."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
actor = Path(sys.argv[1]).resolve(strict=True)
initializer = (generated / "capacity-lock-actor").resolve(strict=True)
go = Path(shutil.which("go") or "").resolve(strict=True)
fixture = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🧪️tests/runtime-independent-tools.json"
cases = json.loads(fixture.read_bytes())
rows = []
short_base = os.environ.get("SEMIO_PROOF_SHORT_BASE", str(generated))

with tempfile.TemporaryDirectory(dir=short_base, prefix="rt-") as directory:
    root = Path(directory)
    (root / "🧰️framework").symlink_to(checkout / "🧰️framework", target_is_directory=True)
    (root / "package.json").write_text(json.dumps({"workspaces": []}))
    (root / "📋️project.json").write_text("{}")
    state = root / "state"
    state.mkdir()
    assert len(str(state).encode("utf-16-le")) <= 240
    runtime = state / "empty-runtime"
    gate = state / "gate"
    subprocess.run([initializer, "--init", gate], capture_output=True, check=True, timeout=10)

    excluded = {"REPO_ROOT", "GOENV", "GOTOOLCHAIN"}
    env = {key: value for key, value in os.environ.items()
           if not key.startswith("SEMIO_") and key not in excluded}
    env.update(
        SEMIO_WORKSPACE_ROOT=str(root),
        REPO_ROOT=str(root),
        SEMIO_RUNTIME_CACHE=str(runtime),
        SEMIO_REPO_PROFILE="1",
        SEMIO_RUNTIME_MIRROR="http://127.0.0.1:1",
        SEMIO_TOOL_PYTHON=sys.executable,
        SEMIO_TOOL_GO=str(go),
        SEMIO_MACHINE_STATE_DIRECTORY=str(state),
        SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),
        GOENV="off",
        GOTOOLCHAIN="local",
    )

    for case in cases:
        tool = case["tool"]
        capture = case["capture"]
        flags = ["--capture-tool-v1"] if capture else (["--light"] if tool == "python" else [])
        command = [actor, "--repo", root, "--lang=" + case["language"],
                   "tools", "exec", *flags, tool, "--", *case["arguments"]]
        direct = sys.executable if tool == "python" else go
        expected = subprocess.check_output([direct, *case["arguments"]], cwd=root, env=env)
        result = subprocess.run(command, cwd=root, env=env, capture_output=True, timeout=30)
        assert result.returncode == 0, (case, result.returncode, result.stderr[-3000:])
        if capture:
            payload = json.loads(result.stdout)
            assert payload["status"] == 0 and payload["signal"] is None and payload["stderr"] == "", payload
            actual = payload["stdout"].encode()
        else:
            actual = result.stdout
        assert actual == expected, (case, actual, expected)
        assert b"door.runtime" not in result.stderr, result.stderr[-3000:]
        assert not runtime.exists(), runtime
        assert not list((gate / "grants").glob("*.json")), gate
        if tool == "go":
            assert b"tools.exec.native-admitted" in result.stderr, result.stderr[-3000:]
        rows.append({"case": case, "status": result.returncode,
                     "stdout": result.stdout.decode(errors="replace"),
                     "stderr": result.stderr.decode(errors="replace")})

    receipt = {
        "binary": str(actor),
        "sha256": hashlib.sha256(actor.read_bytes()).hexdigest(),
        "python": sys.executable,
        "go": str(go),
        "stateUtf16": len(str(state).encode("utf-16-le")) // 2,
        "runtimeCreated": runtime.exists(),
        "cases": rows,
    }
    output = generated / "routes" / ("runtime-independent-tools-" + receipt["sha256"][:12] + ".json")
    output.write_text(json.dumps(receipt, indent=2, ensure_ascii=False))
    print(json.dumps({"sha256": receipt["sha256"], "go": str(go),
                      "cases": len(rows), "runtimeCreated": runtime.exists()}))
