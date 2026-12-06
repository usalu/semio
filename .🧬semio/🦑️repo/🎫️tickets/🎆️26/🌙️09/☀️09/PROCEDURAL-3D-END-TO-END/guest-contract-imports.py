from pathlib import Path
import sqlite3
import tomllib

plugin = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
manifest = tomllib.loads((plugin / "🧬️guest-contract/📦️packages/🦀️rust/Cargo.toml").read_text())
failure = (plugin / "⚛️reactor/🎟️context/🌉️call/📤️failure/🦀️.rs").read_text()
turn = (plugin / "⚛️reactor/🎟️context/🌉️call/📤️turn-output/🦀️.rs").read_text()
cursor = Path("🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/🦀️.rs").read_text()
kernel = Path("🧰️framework/🔨️modules/🎠️kernel/🦀️.rs").read_text()
checks = [
    ("cursor", "use semio_framework_pack_record_encode_cursor::BorrowedProjectedPackCursor;" in failure and "semio-framework-pack-record-encode-cursor" in manifest["dependencies"] and "pub struct BorrowedProjectedPackCursor" in cursor),
    ("turn", "use semio_framework_kernel::TurnResult;" in turn and "semio-framework-kernel" in manifest["dependencies"] and "pub struct TurnResult" in kernel),
    ("test_decoder", "semio_os_pack::pack_rt::decode_wire_value" in failure and "semio-os-pack" in manifest["dev-dependencies"]),
    ("no_facades", "semio_os_kernel::" not in failure and "semio_framework::" not in turn and "semio-framework" not in manifest["dependencies"] and "semio-os-kernel" not in manifest["dependencies"]),
]
with sqlite3.connect(":memory:") as oracle:
    oracle.execute("create table checks(name text primary key, passed integer)")
    oracle.executemany("insert into checks values (?, ?)", checks)
    print(oracle.execute("select * from checks order by name").fetchall())
    assert oracle.execute("select count(*) from checks where not passed").fetchone()[0] == 0
