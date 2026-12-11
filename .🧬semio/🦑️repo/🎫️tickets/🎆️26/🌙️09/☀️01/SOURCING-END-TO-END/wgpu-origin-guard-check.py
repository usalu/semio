"""🪪️ Compare the native document origin predicate with independent SQLite vectors."""
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import tomllib

engine = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
bridge = engine / "🧱️elements/🌉️ProgramBridge"
source = bridge / "🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs"
fixture = bridge / "🧪️tests/📦️frame/🧫️attributed-document-effects.json"
prefix = "origin.receiver != instance_id"
guard = prefix + source.read_text().split("if " + prefix, 1)[1].split("\n    {", 1)[0]
build = Path(__file__).parent / "🗑️generated/native-dec10"
build.mkdir(parents=True, exist_ok=True)
channel = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
rustc = subprocess.check_output(["rustup", "which", "--toolchain", channel, "rustc"], text=True).strip()
program = build / "wgpu_origin_guard.rs"
binary = build / ("wgpu_origin_guard.exe" if os.name == "nt" else "wgpu_origin_guard")
rows = json.loads(fixture.read_text())["cases"]
db = sqlite3.connect(":memory:")
commands = []
for case in rows:
    token = case["origin"]
    values = (case["instance"], token["receiver"], token["operation"], token["generation"], token["sequence"], token["attempt"], case["packBytes"], case["sprBytes"])
    result, = db.execute("""
        WITH input(instance, receiver, operation, generation, sequence, attempt, pack, spr)
        AS (VALUES (?, ?, ?, ?, ?, ?, ?, ?))
        SELECT instance=receiver AND receiver BETWEEN 0 AND 4294967295 AND sequence BETWEEN 0 AND 4294967295
          AND attempt BETWEEN 1 AND 255 AND pack+spr <= 16777216
          AND operation NOT GLOB '*[^0-9]*' AND operation <> '' AND (operation='0' OR substr(operation,1,1)<>'0')
          AND (length(operation)<20 OR length(operation)=20 AND operation<='18446744073709551615')
          AND generation NOT GLOB '*[^0-9]*' AND generation <> '' AND (generation='0' OR substr(generation,1,1)<>'0')
          AND (length(generation)<20 OR length(generation)=20 AND generation<='18446744073709551615')
        FROM input
    """, values).fetchone()
    assert bool(result) == case["accepted"], case
    if 0 <= token["receiver"] <= 4294967295 and case["packBytes"] + case["sprBytes"] <= 16777216:
        instance, receiver, operation, generation, _, attempt, *_ = values
        expected = str(case["accepted"]).lower()
        commands.append(f'assert_eq!(accepted({instance}, Origin {{ receiver: {receiver}, operation: "{operation}".into(), generation: "{generation}".into(), attempt: {attempt} }}), {expected}, "{{:?}}", ({receiver}, {attempt}));')
program.write_text("struct Origin { receiver: u32, operation: String, generation: String, attempt: u8 }\n" +
    f"fn accepted(instance_id: u32, origin: Origin) -> bool {{ !({guard}) }}\nfn main() {{\n" +
    "\n".join(commands) + "\n}\n")
subprocess.run([str(rustc), "--edition=2024", "-o", str(binary), str(program)], check=True)
subprocess.run([str(binary)], check=True)
print(f"{len(rows)} SQLite vectors, {len(commands)} extracted Rust predicate cases")
