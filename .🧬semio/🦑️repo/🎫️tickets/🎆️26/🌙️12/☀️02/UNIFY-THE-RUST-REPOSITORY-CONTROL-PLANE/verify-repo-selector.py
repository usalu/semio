"""📍 Exercise filesystem arguments, checkout selection and retained process custody."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
source_gate, backend = map(lambda value: Path(value).resolve(), sys.argv[1:])
registry_path = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json")
source_registry = json.loads((checkout / registry_path).read_bytes())
source_registry["messages"]["versionImplementation"]["en"] += " Selected checkout."
machine = json.loads((checkout / ".cache/f/machine.json").read_bytes())

with tempfile.TemporaryDirectory(dir=generated, prefix="selector-") as work:
    stage = Path(work)
    gate = stage / "repo"
    shutil.copy2(source_gate, gate)
    if os.name == "nt":
        gate = gate.rename(stage / "repo.exe")
    companion = gate.with_name("repo-build.exe" if os.name == "nt" else "repo-build")
    shutil.copy2(backend, companion)
    chosen = stage / ("Répo 🍃 " if os.name != "nt" else "Répo 🍃")
    chosen.mkdir()
    caller = stage / "caller"
    caller.mkdir()
    source, dest = checkout, chosen
    for part, branch in zip(registry_path.parts, registry_path.parts[1:]):
        source /= part
        dest /= part
        dest.mkdir()
        for entry in source.iterdir():
            if entry.name != branch:
                (dest / entry.name).symlink_to(entry, target_is_directory=entry.is_dir())
    (chosen / "package.json").write_text('{"workspaces":[]}')
    (chosen / "📋️project.json").write_text("{}")
    registry = chosen / registry_path
    registry.write_text(json.dumps(source_registry, ensure_ascii=False))
    probe = caller / "probe.ts"
    probe.write_text('console.log(JSON.stringify({cwd:process.cwd(),root:process.env.SEMIO_WORKSPACE_ROOT,args:process.argv.slice(2)}));')
    environment = {name: value for name, value in os.environ.items() if not name.startswith("SEMIO_")}
    environment.update(SEMIO_WORKSPACE_ROOT=str(caller), REPO_ROOT=str(caller), SEMIO_LANGUAGE="en",
                       SEMIO_RUNTIME_CACHE=str(stage / "u"), SEMIO_AGENT_SESSION_DIRECTORY=str(stage / "sessions"))
    environment["SEMIO_FLEET_STORE_ROOT"] = machine["storeRoot"]
    relative = "../" + chosen.name

    def run(program, *arguments, data=None, cast=True):
        return subprocess.run([program, *arguments], cwd=caller, env=environment,
                              input=data, capture_output=True, text=cast, timeout=30)

    native_version = run(gate, "--repo", relative, "--version")
    go_version = run(companion, "--repo=" + relative, "--version")
    assert native_version.returncode == go_version.returncode == 0, (native_version.stderr, go_version.stderr)
    assert native_version.stdout == go_version.stdout and "Selected checkout." in native_version.stdout
    nested = chosen / "nested"
    nested.mkdir()
    if os.name != "nt":
        (caller / "route").symlink_to(nested, target_is_directory=True)
        for artifact in [gate, companion]:
            physical = run(artifact, "--repo", "route/..", "--version")
            assert physical.returncode == 0 and "Selected checkout." in physical.stdout, physical.stderr
    for artifact in [gate, companion]:
        nested_only = run(artifact, "--repo", relative + "/nested", "--version")
        assert "Selected checkout." not in nested_only.stdout
    session = run(gate, "--repo", relative, "session", "open", "--agent", "repo-selector", "--json")
    assert session.returncode == 0, session.stderr
    spelling = str(chosen.resolve()).replace("\\", "/")
    if sys.platform in {"darwin", "win32"}:
        spelling = spelling.lower()
    key = hashlib.sha256(b"semio-agent-session/v1\0worktree\0" + spelling.encode()).hexdigest()[:12]
    assert json.loads(session.stdout)["session"]["worktree"] == key

    init = json.dumps({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"root-probe","version":"1"}}}) + "\n"
    for artifact in [gate, companion]:
        mcp = run(artifact, "--repo", relative, "mcp", data=init)
        assert mcp.returncode == 0 and json.loads(mcp.stdout)["id"] == 1, mcp.stderr
        missing = run(artifact, "--repo", "--version")
        assert missing.returncode == 2 and "--repo requires a directory" in missing.stderr
        duplicate = run(artifact, "--repo", relative, "--repo=" + relative, "mcp")
        assert duplicate.returncode == 2 and "--repo specified twice" in duplicate.stderr
        duplicate_mcp = run(artifact, "--repo", relative, "mcp", "--repo", relative)
        assert duplicate_mcp.returncode != 0 and "--repo specified twice" in duplicate_mcp.stderr

    arguments = ["probe.ts", "--repo", "literal 🧪", ""]
    expected = {"cwd": str(caller.resolve()), "root": str(chosen.resolve()), "args": arguments[1:]}
    native = run(gate, "--repo=" + relative, *arguments)
    assert native.returncode == 0 and json.loads(native.stdout) == expected, native.stderr
    source_registry["cache"]["mirrorEnvironment"] = "SEMIO_SELECTOR_TEST_MIRROR"
    registry.write_text(json.dumps(source_registry, ensure_ascii=False))
    retained = run(gate, "--repo", relative, *arguments)
    assert retained.returncode == 0 and json.loads(retained.stdout) == expected, retained.stderr

    if os.name != "nt":
        observer = stage / "observe.py"
        observer.write_text("import json,os,sys\nprint(json.dumps({'args':[os.fsencode(v).hex() for v in sys.argv[1:]],'cwd':os.getcwd(),'root':os.environ.get('SEMIO_WORKSPACE_ROOT')}))\n")
        companion.unlink()
        companion.write_text('#!/bin/sh\nexec "$PROBE_PYTHON" "$PROBE_OBSERVER" "$@"\n')
        companion.chmod(0o700)
        environment.update(PROBE_PYTHON=sys.executable, PROBE_OBSERVER=str(observer))
        raw_arguments = [b"--repo", os.fsencode(relative), b"probe.ts", b"raw-\xff", b""]
        raw = run(gate, *raw_arguments, cast=False)
        assert raw.returncode == 0, raw.stderr
        observed = json.loads(raw.stdout)
        assert observed.pop("args")[1:] == [arg.hex() for arg in raw_arguments]
        assert observed == {"cwd":str(caller.resolve()),"root":str(chosen.resolve())}
        binding = bytes.fromhex(json.loads(raw.stdout)["args"][0]).decode()
        assert binding.startswith("--semio-repo-registry-handoff=")
        assert json.loads(binding.split("=", 1)[1]) == {"root":str(chosen.resolve()),"sha256":hashlib.sha256(registry.read_bytes()).hexdigest()}
    print("verified native version, Rust/Go MCP, selector refusals, script and guarded Go cwd/argv, and POSIX raw arguments")
