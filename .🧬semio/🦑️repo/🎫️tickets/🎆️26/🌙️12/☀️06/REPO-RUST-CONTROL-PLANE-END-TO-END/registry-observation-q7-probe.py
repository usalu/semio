"""🔬 Run the live registry tests with q7-authenticated native archives."""
from pathlib import Path
helper = Path(__file__).with_name("tool-admission-q7-probe.py")
source = helper.read_text()
prefix, marker, _ = source.partition('name = "semio_framework_capacity_run_request"')
if not marker:
    raise RuntimeError("Archive helper anchor changed")
exec(compile(prefix, str(helper), "exec"))

name = "semio_framework_schema_validator"
stem, direct = registration(name, "3")
closed, search = closure(direct)
serde = [mapping for key, mapping in closed.items() if key.rpartition("-")[0] == "serde_json"]
assert len(serde) == 1
for mapping in [direct, serde[0], *closed.values()]:
    for path in mapping.values():
        pinned(path)
        key = pinned(Path(str(path) + ".semio-key"))
        record = json.loads(key.read_bytes())
        assert record["version"] == 1 and len(record["key"]) == 64
        assert hashlib.sha256(path.read_bytes()).hexdigest() == record["sha256"], path
linker = target_lib.parent / "bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="registry-", dir=ticket / "🗑️generated") as temporary:
    private = Path(temporary)
    aliases = private / "d"
    aliases.mkdir()
    for internal, artifacts in closed.items():
        for kind, path in artifacts.items():
            (aliases / f"lib{internal}{kind}").symlink_to(path)
    env = {**os.environ, "SDKROOT": str(sdk), "TMPDIR": temporary, "TMP": temporary, "TEMP": temporary}
    executable = private / "registry-tests"
    options = [compiler, "--test", "--edition=2021", "-Cdebuginfo=0", "-Copt-level=0", "-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(linker), str(ticket / "registry-observation-harness.rs"), "-o", str(executable), *paths({aliases})]
    for crate, mapping in [(name, direct), ("serde_json", serde[0])]:
        options += [f"--extern={crate}={pinned(mapping[kind])}" for kind in (".rmeta", ".rlib")]
    subprocess.run(options, check=True, env=env)
    subprocess.run([executable], check=True, env=env)
    assert all(stamp(path) == facts for path, facts in parts.items())
