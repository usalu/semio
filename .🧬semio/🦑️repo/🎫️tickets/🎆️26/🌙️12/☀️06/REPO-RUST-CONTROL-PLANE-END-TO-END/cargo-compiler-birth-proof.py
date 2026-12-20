import csv
import json
import pathlib
import platform
import sqlite3
import subprocess
import tempfile
import tomllib


root = pathlib.Path.cwd()
ticket = pathlib.Path(__file__).parent
source = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native"
broker = source / "🛰️broker"
attempt = broker / "🔖️attempt/🦀️.rs"
peer = broker / "🔗️peer/🦀️.rs"
pending = source / "🌱️growth/🔐️pending/🦀️.rs"
identity = root / "🧰️framework/🔨️modules/🏃️process/🔖️identity/🦀️.rs"
fixture = attempt.parent / "🧪️tests/compiler-birth.tsv"
channel = tomllib.loads((root / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
arch = {"arm64": "aarch64", "AMD64": "x86_64"}.get(platform.machine(), platform.machine())
system = {"Darwin": "apple-darwin", "Linux": "unknown-linux-*", "Windows": "pc-windows-*"}[platform.system()]
[toolchain] = sorted((pathlib.Path.home() / ".rustup/toolchains").glob(f"{channel}-{arch}-{system}"))
suffix = ".exe" if platform.system() == "Windows" else ""
rustc = toolchain / "bin" / f"rustc{suffix}"
rustfmt = toolchain / "bin" / f"rustfmt{suffix}"

with fixture.open() as stream, sqlite3.connect(":memory:") as store:
    vectors = list(csv.DictReader(stream, delimiter="\t"))
    for row in vectors:
        (verdict,) = store.execute("""
            select (:owner_pid, :owner_birth, :owner_boot) = (:seen_pid, :seen_birth, :seen_boot)
                and :owner_pid not in ('0', '20')
                and :within_cargo = 'yes' and :live_parent = 'yes'
        """, row).fetchone()
        assert verdict == int(row["expected_acquires"]), row["name"]
    print(f"SQLite agreed on {len(vectors)} compiler birth and parent vectors", flush=True)

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="birth-", dir=generated) as scratch:
    scratch = pathlib.Path(scratch).resolve()
    harness = scratch / "harness.rs"
    harness.write_text(
        f"#[path={json.dumps(str(peer), ensure_ascii=False)}] mod peer;\n"
        f"#[path={json.dumps(str(attempt), ensure_ascii=False)}] mod attempt;\n"
        f"mod growth {{ #[path={json.dumps(str(pending), ensure_ascii=False)}] pub mod pending; }}\n"
    )
    subprocess.run([rustfmt, "--edition", "2024", "--emit", "stdout", broker / "🦀️.rs"], cwd=scratch, check=True, stdout=subprocess.DEVNULL)
    library = scratch / "libsemio_framework_process_identity.rlib"
    subprocess.run([rustc, "--edition=2024", "--crate-type=rlib", "--crate-name", "semio_framework_process_identity", identity, "-o", library], cwd=scratch, check=True)
    test = scratch / f"harness{suffix}"
    subprocess.run([rustc, "--edition=2024", "--test", "-Awarnings", "--extern", f"semio_framework_process_identity={library}", harness, "-o", test], cwd=scratch, check=True)
    subprocess.run([test, "--test-threads=1"], cwd=scratch, check=True)
