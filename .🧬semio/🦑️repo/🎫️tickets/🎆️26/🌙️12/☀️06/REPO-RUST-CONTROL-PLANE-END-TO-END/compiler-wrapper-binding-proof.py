"""🎟️ Drive the exact compiler wrapper against a fake compiler and a private broker."""
import json
import hashlib
import os
from pathlib import Path
import socket
import sqlite3
import subprocess
import sys
import tempfile
import tomllib

ticket = Path(__file__).parent.resolve()
admission = Path("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission").resolve()
cases = json.loads((admission / "🧪️tests/🔣️broker-binding.json").read_bytes())
schema = json.loads((admission / "🧬️schema/🔣️.json").read_bytes())["definitions"]
manifest = tomllib.loads((admission / "📦️packages/🦀️rust/Cargo.toml").read_text())

def canonical_wire(value):
    if isinstance(value, dict):
        return {key: canonical_wire(item) for key, item in value.items()
                if key not in ("description", "title", "$comment") or not isinstance(item, str)}
    return [canonical_wire(item) for item in value] if isinstance(value, list) else value

wire = canonical_wire({name: schema[name] for name in schema["WireProtocolV1"]["const"]})
digest = hashlib.sha256(json.dumps(wire, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode())
assert digest.hexdigest() == manifest["package"]["metadata"]["semio"]["admission"]["protocol"], digest.hexdigest()
with sqlite3.connect(":memory:") as db:
    actual = db.execute(
        """
        SELECT CASE
            WHEN NOT json_extract(value, '$.unit') THEN 37
            WHEN NOT json_extract(value, '$.managed') AND json_extract(value, '$.broker') IS NULL
                 AND json_extract(value, '$.pass') IS NULL THEN 37
            WHEN length(json_extract(value, '$.broker')) > 0 AND length(json_extract(value, '$.pass')) > 0
                 AND json_extract(value, '$.passEncoding') IS NULL THEN 37
            ELSE 2 END
        FROM json_each(?) ORDER BY key
        """,
        (json.dumps(cases),),
    ).fetchall()
assert actual == [(row["exit"],) for row in cases]
print(f"SQLite checked {len(cases)} wrapper decisions", flush=True)

with tempfile.TemporaryDirectory(prefix="cwb-", dir=ticket / "🗑️generated") as temporary:
    folder = Path(temporary)
    wrapper = folder / "wrapper"
    faux_source = folder / "faux.rs"
    faux_source.write_text('fn main() { std::process::exit(37); }\n', encoding="utf-8")
    environment = {**os.environ, "SDKROOT": sys.argv[2], "TMPDIR": temporary, "TMP": temporary, "TEMP": temporary}
    for key in ("SEMIO_CARGO_WRAPPER", "SEMIO_BUILD_BROKER", "SEMIO_BUILD_PASS"):
        environment.pop(key, None)
    for source, output in ((admission / "🚪️standalone.rs", wrapper), (faux_source, folder / "rustc")):
        subprocess.run([sys.argv[1], "--edition=2024", "--crate-name", "wrapper_fixture", "-Cdebuginfo=0", source, "-o", output], check=True, env=environment)
    if "--red" not in sys.argv:
        suite = folder / "wrapper-tests"
        subprocess.run([sys.argv[1], "--edition=2024", "--crate-name", "wrapper_fixture", "-Cdebuginfo=0", "--test",
                        admission / "🚪️standalone.rs", "-o", suite], check=True, env=environment)
        subprocess.run([suite, "--exact", "scheduler::tests::compiler_wrapper_binding_matches_the_admission_policy"], check=True, env=environment)
    (folder / "wasm-opt").symlink_to("rustc")
    os.chdir(folder)
    for row in cases:
        if "--red" in sys.argv and row["name"] != "managed-no-binding":
            continue
        address = row["broker"]
        if address == "native-path":
            address = os.fsencode("private-é.sock") if sys.platform == "darwin" else b"private-\xff.sock"
        pass_value = b"cargo-\xff" if row.get("passEncoding") == "native-bytes" else row["pass"]
        env = os.fsencode
        child_environment = {env(key): env(value) for key, value in environment.items()}
        for key, value in ((b"SEMIO_CARGO_WRAPPER", b"1" if row["managed"] else None), (b"SEMIO_BUILD_BROKER", address), (b"SEMIO_BUILD_PASS", pass_value)):
            if value is not None:
                child_environment[key] = env(value)
        if row["tool"] == "rustc":
            args = ["--crate-name", "fixture", "fixture.rs", "--emit=link"] if row["unit"] else ["-vV"]
        else:
            args = ["fixture.wasm"] if row["unit"] else ["--version"]
        command = [wrapper, folder / row["tool"], *args]
        if row["unit"] and address and pass_value and row["exit"] != 2:
            with socket.socket(socket.AF_UNIX) as listener:
                listener.settimeout(4)
                listener.bind(address)
                listener.listen(1)
                with subprocess.Popen(command, env=child_environment, stderr=subprocess.PIPE) as child:
                    accepted, _ = listener.accept()
                    with accepted, accepted.makefile("rb") as lines:
                        accepted.settimeout(4)
                        request = json.loads(lines.readline())
                        assert (request["op"], request["pass"], request["crate"]) == ("admit", row["pass"], "fixture"), request
                        accepted.sendall(b'{"v":1,"op":"verdict","admitted":true}\n')
                        for line in lines:
                            message = json.loads(line)
                            if message["op"] == "done":
                                assert message["exit"] == 37, message
                                break
                        else:
                            raise AssertionError("missing terminal broker report")
                        stderr = child.communicate(timeout=4)[1]
                os.unlink(address)
        else:
            child = subprocess.run(command, env=child_environment, capture_output=True, timeout=4)
            stderr = child.stderr
        assert child.returncode == row["exit"], (row["name"], child.returncode, stderr)
        if row["exit"] == 2:
            assert b"compiler broker binding is incomplete" in stderr, (row["name"], stderr)
        print(f'{row["name"]}: {child.returncode}', flush=True)
