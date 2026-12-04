"""🗂 Verify registry refusal and handoff through every public launch route."""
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
source_gate, go = map(lambda value: Path(value).resolve(), sys.argv[1:])
registry_path = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json")
source_registry = checkout / registry_path
cases = json.loads((source_registry.parent / "🧪️tests/🔣️.json").read_bytes())

def revised(row):
    instance = json.loads(source_registry.read_bytes())
    if row["op"] in {"set", "remove"}:
        current = instance
        for part in row["path"][:-1]:
            current = current[part]
        key = row["path"][-1]
        if row["op"] == "set":
            current[key] = row["value"]
        else:
            del current[key]
    encoded = json.dumps(instance, ensure_ascii=False)
    return '{"contract":1,' + encoded[1:] if row["op"] == "duplicate" else encoded

with tempfile.TemporaryDirectory(dir=generated, prefix="registry-") as work:
    stage = Path(work)
    gate = stage / "repo"
    shutil.copy2(source_gate, gate)
    companion = stage / "repo-build"
    companion.write_text("#!/bin/sh\nprintf '%s\\n' 'retained registry route'\nexit 42\n")
    companion.chmod(0o700)
    root = stage / "r"
    root.mkdir()
    source, destination = checkout, root
    for part, next_branch in zip(registry_path.parts, registry_path.parts[1:]):
        source /= part
        destination /= part
        destination.mkdir()
        for sibling in source.iterdir():
            if sibling.name != next_branch:
                (destination / sibling.name).symlink_to(sibling, target_is_directory=sibling.is_dir())
    (root / "package.json").write_text('{"workspaces":[]}')
    (root / "📋️project.json").write_text("{}")
    (root / "run.ts").write_text("throw Error('unexpected script launch');")
    registry = root / registry_path
    env = {name: value for name, value in os.environ.items() if not name.startswith("SEMIO_")}
    env.update(SEMIO_WORKSPACE_ROOT=str(root), SEMIO_LANGUAGE="en", XDG_DATA_HOME=str(stage / "empty-stage0"), CARGO_NET_OFFLINE="true")
    routes = {
        "script": ["run.ts"],
        "build": ["run", "fixture:build"],
        "workspace": ["dev", "mcp", "stdio", "os"],
    }

    def run(binary, command):
        return subprocess.run([binary, *command], cwd=root, env=env, text=True, capture_output=True, timeout=10)

    compared = 0
    for row in cases:
        state = row["native"]
        if state == "native":
            continue
        registry.write_text(revised(row))
        for route, command in routes.items():
            reply = run(gate, command)
            if state == "handoff":
                assert (reply.returncode, reply.stdout.strip()) == (42, "retained registry route"), (route, row["name"], reply)
            else:
                assert reply.returncode == 2 and "runtime registry" in reply.stderr and "Laufzeitregistratur" in reply.stderr and not reply.stdout, (route, row["name"], reply)
        if not row["go"] and row["name"] != "changed placeholders in one language":
            expected = run(go, routes["script"])
            got = run(gate, routes["script"])
            assert (got.returncode, got.stderr) == (expected.returncode, expected.stderr), (row["name"], got, expected)
            compared += 1
    print(len(routes), "public routes exercised across", sum(row["native"] != "native" for row in cases), "cases;", compared, "exact Go diagnostics")

    platform = {"darwin":"darwin", "linux":"linux", "win32":"win32"}[sys.platform]
    only = next(row for row in cases if row["name"] == "single host release")
    instance = json.loads(revised(only))
    distributions = json.loads(source_registry.read_bytes())["runtimes"]["bun"]["distributions"]
    instance["runtimes"]["bun"]["distributions"] = [next(row for row in distributions if row["platform"] != platform)]
    registry.write_text(json.dumps(instance,ensure_ascii=False))
    for language in ("en","de"):
        env["SEMIO_LANGUAGE"] = language
        native, reference = run(gate,routes["script"]), run(go,routes["script"])
        assert native.returncode == reference.returncode == 2 and native.stderr == reference.stderr and not native.stdout, (native,reference)
    env["SEMIO_LANGUAGE"] = "en"
    print("Both public implementations reported the missing host distribution in both languages.")

    authority = next(row for row in cases if row["name"] == "same archive digest with revised size")
    snapshot = revised(authority)
    registry.write_text(snapshot)
    machine = json.loads((checkout / ".cache/f/machine.json").read_bytes())
    env.update(PROOF_BACKEND=str(go), SEMIO_FLEET_STORE_ROOT=machine["storeRoot"], SEMIO_RUNTIME_CACHE=str(stage / "u"))
    env.pop("CARGO_NET_OFFLINE")
    companion.write_text('#!/bin/sh\nexec "$PROOF_BACKEND" "$@"\n')
    (root / "run.ts").write_text("""
        console.log(JSON.stringify({
            args: process.argv.slice(2),
            leaked: Object.keys(process.env).some(name => /REGISTRY_HANDOFF/.test(name))
        }));
    """)
    command = [*routes["script"], "a b", ""]
    intact = run(gate, command)
    assert intact.returncode == 0, intact.stderr
    assert json.loads(intact.stdout) == {"args": ["a b", ""], "leaked": False}

    replacement = stage / "mutation.json"
    replacement.write_text("\n" + snapshot)
    env.update(PROOF_REPLACEMENT=str(replacement), PROOF_TARGET=str(registry))
    companion.write_text('#!/bin/sh\n/bin/mv "$PROOF_REPLACEMENT" "$PROOF_TARGET"\nexec "$PROOF_BACKEND" "$@"\n')
    replaced = run(gate, command)
    assert replaced.returncode == 2 and "changed after native validation" in replaced.stderr and not replaced.stdout, replaced
    assert registry.read_text() == "\n" + snapshot

    registry.write_text(snapshot)
    other = stage / "foreign"
    other.mkdir()
    (other / "package.json").write_text('{"workspaces":[]}')
    (other / "📋️project.json").write_text("{}")
    (other / "🧰️framework").symlink_to(root / "🧰️framework", target_is_directory=True)
    env.update(PROOF_OTHER=str(other))
    companion.write_text('#!/bin/sh\nSEMIO_WORKSPACE_ROOT="$PROOF_OTHER" exec "$PROOF_BACKEND" "$@"\n')
    foreign = run(gate, command)
    assert foreign.returncode == 2 and "changed after native validation" in foreign.stderr and not foreign.stdout, foreign
    print("verified exact Go handoff; argument and environment scope; atomic concurrent replacement; foreign checkout")

