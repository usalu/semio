"""🐧 Build the sealed dashboard journeys for the native Linux guest."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
source = Path.cwd() / ".cache/s/706d83b4acab"
source_digest = "706d83b4acab0bc6c99ffc3162c16d932a1f7f9dcdb9486b0cb6c2f45bf76b56"
plan = json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
assert plan["id"] == os.environ["SEMIO_HOST_CAPACITY_GRANT"]


def digest(path):
    """🔏️ Witness the exact driver and fixture material bytes."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


rows = source / ".snapshot.rows"
assert digest(rows) == source_digest
seal = {name: fields[0] for kind, name, *fields in
        (line.split("\t") for line in rows.read_text().splitlines()) if kind == "f"}
dashboard, = source.glob("🧰*/🛍*/🦑*/🔨*/🎛️dashboard")
suite = dashboard / "🧪️tests/🧭️journeys"
manifest, = suite.glob("📦*/🦀*rust/Cargo.toml")
fixture = dashboard / "🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json"
fixture_reader, = source.glob("🧰*/🔨*/🧪*/🧲*/📦*/🦀*rust/Cargo.toml")
materials = {p: seal[p.relative_to(source).as_posix()]
             for p in (manifest, fixture, fixture_reader,
                       *suite.rglob("*.rs"), *fixture_reader.parents[2].rglob("*.rs"))}
assert all(digest(path) == expected for path, expected in materials.items())
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
tools = toolchain / "lib/rustlib/aarch64-apple-darwin/bin"
linker = generated / "linux-lease-cc"
log_name = "706d-dashboard-linux-driver"
lock = "dl/test-lock"
(generated / lock).mkdir(parents=True, exist_ok=True)
env = dict(os.environ, SEMIO_CROSS_CARGO=str(toolchain / "bin/cargo"), SEMIO_TICKET_MANIFEST=str(manifest),
           SEMIO_TICKET_TARGET="dl/driver", SEMIO_TICKET_LOCK=lock, SEMIO_TICKET_CARGO_JOBS="1", CARGO_TERM_COLOR="never",
           CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=str(linker), CC_aarch64_unknown_linux_musl=str(linker),
           AR_aarch64_unknown_linux_musl=str(tools / "llvm-ar"),
           CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS=f"-Clink-arg=-fuse-ld={tools / 'gcc-ld/ld.lld'}")
subprocess.run([sys.executable, ticket / "verify-native.py", log_name, "test",
                "--target=aarch64-unknown-linux-musl", "--test", "journeys", "--no-run"], check=True, env=env)
log = generated / (log_name + ".log")
driver = Path(re.search(r"Executable .*? \((.+?)\)", log.read_text())[1])
assert driver.is_file() and all(digest(path) == expected for path, expected in materials.items())
receipt = {"sourceDigest": source_digest, "driver": str(driver), "sha256": digest(driver), "log": str(log),
           "target": "aarch64-unknown-linux-musl",
           "materials": {p.relative_to(source).as_posix(): expected for p, expected in materials.items()}}
(generated / "routes/706d-dashboard-linux-driver.json").write_text(json.dumps(receipt, ensure_ascii=False))
print(json.dumps(receipt))
