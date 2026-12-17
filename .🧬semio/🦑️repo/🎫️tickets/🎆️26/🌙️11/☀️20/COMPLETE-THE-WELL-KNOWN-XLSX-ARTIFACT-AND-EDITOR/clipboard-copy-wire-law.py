"""Run the actual bounded writer with the locally cached serde_json libraries."""
from pathlib import Path
import json
import re
import struct
import subprocess
import sys

ticket = Path(sys.argv[1])
output = (ticket / "🗑️generated/copy-writer").resolve()
disk = Path(".cache/b/r/m/u/l/d/b/debug/build").resolve()
compiler, = (Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc")
library, = disk.glob("serde_json/*/out/libserde_json-*.rmeta")
metadata = subprocess.check_output([compiler, "-Zls=root", library], text=True, cwd=output)
sysroot = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
dependencies = output / "dependencies"
dependencies.mkdir(exist_ok=True)
for path in (library, library.with_suffix(".rlib")):
    link = dependencies / path.name
    if not link.exists():
        link.symlink_to(path)
for name in re.findall(r"^\d+ ([\w-]+) hash ", metadata, re.MULTILINE):
    if list(sysroot.glob(f"lib{name}.*")):
        continue
    for extension in ("rmeta", "rlib"):
        source, = disk.glob(f"*/*/out/lib{name}.{extension}")
        link = dependencies / source.name
        if not link.exists():
            link.symlink_to(source)
        assert link.resolve() == source
driver = output / "wire-law.rs"
binary = output / "wire-law"
subprocess.run([compiler, "--crate-name", "xlsx_copy_packet_wire", "--edition=2021", str(driver),
    "-L", f"dependency={dependencies}", "--extern", f"serde_json={library}", "--extern", f"serde_json={library.with_suffix('.rlib')}",
    "-o", binary], check=True, cwd=output)
result = subprocess.check_output([binary], text=True, cwd=output)
expect = [(case["sheet"],case["expression"]) for case in json.loads((ticket/"clipboard-copy-wire-cases.json").read_text())]
lines = result.split("\n")[:-1]
assert len(lines) == len(expect)
for line, (sheet, expression) in zip(lines, expect):
    packet = json.loads(line)
    assert (packet["sheet"], packet["row"], packet["column"]) == (sheet, 1, 0)
    assert len(packet["arrays"]) == 2 and all(r["formula"] == expression for r in packet["arrays"])
    row, second = packet["cells"]
    assert row[:3] == [None, False, True]
    assert [struct.pack(">d", value).hex() for value in row[3:6]] == [
        "8000000000000000", "0000000000000001", "7fefffffffffffff",
    ]
    assert row[6] == sheet and second == [{"formula": expression}, {"error": "#REF!"}]
print(f"{len(lines)} bounded native clipboard packets match actual serde_json bytes and CPython semantics")
