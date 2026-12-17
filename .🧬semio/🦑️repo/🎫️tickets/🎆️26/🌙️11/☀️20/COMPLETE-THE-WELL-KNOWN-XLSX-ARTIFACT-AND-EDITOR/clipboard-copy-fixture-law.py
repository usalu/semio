"""Compare exact before/after Copy entry code using a controlled worksheet projection."""
from pathlib import Path
import json
import subprocess
import sys

ticket = Path(sys.argv[1])
output = (ticket / "🗑️generated/copy-writer").resolve()
disk = Path(".cache/b/r/m/u/l/d/b/debug/build").resolve()
compiler, = (Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc")
library, = disk.glob("serde_json/*/out/libserde_json-*.rmeta")
model = (ticket / "clipboard-copy-fixture-model.rs").read_text()
chunks = ["#![allow(dead_code)]", model]
for variant in ("local", "peer"):
    for phase in ("before", "after"):
        text = (output / f"{variant}-{phase}.rs").read_text()
        packet_start = text.index("fn packet_cell")
        if phase == "after":
            packet_start = text.index('#[path = "copy-packet.rs"]')
        packet_end = text.index("fn decode_packet_cell", packet_start)
        tsv_start = text.index("fn append_tab_separated_field")
        tsv_end = text.index("pub fn tab_separated", tsv_start)
        copy_start = text.index("pub fn copy(")
        copy_end = text.index("\n}\n", copy_start) + len("\n}\n")
        packet = text[packet_start:packet_end].replace('"copy-packet.rs"', json.dumps(str(output/"copy-packet.rs"), ensure_ascii=False))
        chunks += [f"mod {variant}_{phase} {{\n    use super::*;", packet, text[tsv_start:tsv_end], text[copy_start:copy_end], "}"]
chunks.append((ticket / "clipboard-copy-fixture-law.rs").read_text())
fixture = output / "copy-fixture.rs"
fixture.write_text("\n".join(chunks))
binary = output / "copy-fixture"
subprocess.run([compiler, "--crate-name", "xlsx_copy_entry_fixture", "--edition=2021", "-O", fixture,
    "-L", f"dependency={output/'dependencies'}", "--extern", f"serde_json={library}",
    "--extern", f"serde_json={library.with_suffix('.rlib')}", "-o", binary], check=True, cwd=output)
raw = subprocess.check_output([binary], text=True, cwd=output)
record = json.loads(raw)
assert record["dense_after"] < record["dense_before"]
assert record["oversized_after"] < record["oversized_before"]
(output / "copy-fixture-allocation.json").write_text(json.dumps(record, indent=2) + "\n")
print(raw.strip())
