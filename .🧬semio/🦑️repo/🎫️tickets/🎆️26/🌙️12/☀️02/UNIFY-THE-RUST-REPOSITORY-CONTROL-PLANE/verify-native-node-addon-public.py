'''🧩 Qualifies the public Node addon state observation independently of the cache key implementation.'''
from hashlib import sha256
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
runtime = runpy.run_path(str(ticket / "verify-native-runtime-versions.py"))
proof, fixture, generated, root, state_alias, host, marker = (
    runtime[key] for key in ("proof", "fixture", "generated", "root", "state_alias", "host", "marker")
)
row = next(row for row in proof["table"]["tools"] if row["id"] == "node-native-core")
schema = root / row["pin"]["file"]
protocol = json.loads(schema.read_bytes())["definitions"]["Protocol"]["const"]
source = schema.parent.parent / "🦀️.rs"
platform, architecture = host.split("-", 1)
target = next(row for row in protocol["targets"] if row["platform"] == platform and row["arch"] == architecture)
addon = protocol["addon"]
pin = str(protocol["version"])
phase = b"tools.verify.native-addon.probe"


def confirm(locale, gate, env, status, *, work=root, expected_pin=pin, observed=True):
    command = proof["command"](locale, "node-native-core")
    command[2] = work
    result = subprocess.run(command, cwd=work, env=env, capture_output=True, timeout=30)
    assert result.returncode == status and marker in result.stderr and b"door.runtime" not in result.stderr, (
        result.returncode, result.stdout, result.stderr[-5000:]
    )
    assert result.stderr.count(phase) == int(observed)
    assert result.stdout.splitlines()[1].split()[1] == expected_pin.encode(), result.stdout
    assert b"tools.verify.native-version.probe" not in result.stderr
    if status == 0:
        assert row["setup"]["script"].encode() in result.stdout
        assert result.stdout.splitlines()[1].split()[2] == expected_pin.encode()
    fixture.check_clean(gate, env)


def alias_source_siblings(live, work, components):
    work.mkdir(parents=True, exist_ok=True)
    name, *remaining = components
    for child in live.iterdir():
        if child.name == name:
            if remaining:
                alias_source_siblings(child, work / name, remaining)
        else:
            (work / child.name).symlink_to(child, target_is_directory=child.is_dir())


def physical_schema_cases(scratch):
    work = scratch / "w"
    work.mkdir()
    relative = schema.relative_to(root)
    alias_source_siblings(root / relative.parts[0], work / relative.parts[0], relative.parts[1:])
    (work / "package.json").write_text('{"workspaces":[]}')
    (work / "📋️project.json").write_text("{}")
    live_schema = work / relative
    designated = scratch / "prepared.node"
    designated.write_bytes(b"presence-only fixture")
    cases = (
        (None, 1, "-", False),
        ('{"Protocol":{"version":"invalid"}}', 1, "-", False),
        ('{"Protocol":{"version":9 broken', 1, "9", True),
        (json.dumps({"definitions":{"Protocol":{"const":{"version":9,"addon":{"environment":{
            "addon":addon["environment"]["addon"]}}}}}}), 0, "9", True),
    )
    for locale in ("en", "de"):
        gate, env, _, _ = proof["prepare"](scratch / f"schema-{locale}", locale)
        env[addon["environment"]["addon"]] = str(designated)
        for document, status, expected_pin, observed in cases:
            if document is None:
                live_schema.unlink(missing_ok=True)
            else:
                live_schema.write_text(document)
            confirm(locale, gate, env, status, work=work, expected_pin=expected_pin, observed=observed)


def controls():
    checked = []
    with tempfile.TemporaryDirectory(prefix="nv-", dir=generated) as scratch:
        scratch = Path(scratch)
        scoped = scratch / "state"
        scoped.mkdir()
        state_alias.symlink_to(scoped, target_is_directory=True)
        try:
            dependency = scoped / "b/d/m"
            dependency.mkdir(parents=True)
            (dependency / "j").symlink_to((root / "node_modules").resolve().parent.parent, target_is_directory=True)
            for locale in ("en", "de"):
                gate, env, _, _ = proof["prepare"](scratch / locale, locale)
                cache = scratch / locale / "runtime-cache"
                env[addon["environment"]["cache"]] = str(cache)
                env.pop(addon["environment"]["addon"], None)
                env.pop(addon["environment"]["linker"], None)
                confirm(locale, gate, env, 1)
                metadata = json.dumps([protocol["version"],protocol["compiler"]["arguments"],target["linkArguments"],None],
                                      separators=(",", ":"), ensure_ascii=False).encode()
                digest = sha256(source.read_bytes() + b"\0" + metadata).hexdigest()[:addon["digestCharacters"]]
                managed = cache.joinpath(*addon["directory"], f"{host}-{digest}", addon["file"])
                managed.parent.mkdir(parents=True)
                managed.write_bytes(b"presence-only fixture")
                confirm(locale, gate, env, 0)
                env[addon["environment"]["linker"]] = '{"version":1,"command":"relative","arguments":[]}'
                confirm(locale, gate, env, 1)
                env.pop(addon["environment"]["linker"])
                designated = scratch / locale / "designated.node"
                env[addon["environment"]["addon"]] = str(designated)
                confirm(locale, gate, env, 1)
                designated.write_bytes(b"presence-only fixture")
                confirm(locale, gate, env, 0)
                checked.append({"locale": locale, "observed": ["missing managed","present managed","invalid linker","missing designated","present designated"]})
            physical_schema_cases(scratch)
            checked.append({"locales": ["en","de"], "schema": ["absent","pin malformed","unreadable schema with known pin","changed pin"]})
        finally:
            state_alias.unlink()
    print(json.dumps(checked, indent=2))


def installed_checks():
    with tempfile.TemporaryDirectory(prefix="ni-", dir=generated) as scratch:
        for locale in ("en", "de"):
            gate, env = fixture.prepare(Path(scratch) / locale, locale, True)
            env.pop("SEMIO_RUNTIME", None)
            confirm(locale, gate, env, 0)
            print(f"{locale} installed Node addon state verified")


if __name__ == "__main__":
    if "--installed-native" in sys.argv[4:]:
        installed_checks()
    else:
        controls()
