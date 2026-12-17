"""🧪 Check the original download boundaries with neutral cases and independent SQLite."""
import json
import shutil
import sqlite3
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

domain = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any")
seeds = json.loads((domain / "✏️editor/📤️step-work/🧪️tests/queue-cases.json").read_text())
database = sqlite3.connect(":memory:")
for case in seeds:
    (accepted,) = database.execute("""
        SELECT mounted_owners > 1 AND requested_budget = 'exact'
        FROM (SELECT ? AS mounted_owners, ? AS requested_budget)
    """, (case["mountedOwners"], case["capacityGrant"])).fetchone()
    assert bool(accepted) == case["producerOwnsQueue"], case

source_file = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/📨️emission/🦀️.rs")
text = source_file.read_text()
helper = text[text.index("fn original_lane_is_empty"):text.index("#[cfg(test)]")]
vectors = (
    (0, 0, 1, True),
    (0, 4, 1, False),
    (1, 4, 1, False),
    (0, 4, 0, True),
    (1, 4, 0, False),
)
checks = []
for length, capacity, width, expected in vectors:
    (empty,) = database.execute("select ?=0 and (?=0 or ?=0)", (length, width, capacity)).fetchone()
    assert bool(empty) == expected
    typ, value = ("u8", "0") if width else ("()", "()")
    checks.append(f'let mut lane = Vec::<{typ}>::with_capacity({capacity}); lane.resize({length}, {value}); assert_eq!(original_lane_is_empty(&lane), {str(expected).lower()});')

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="download-boundaries-", dir=generated) as tmp:
    path = Path(tmp) / "main.rs"
    binary = Path(tmp) / "witness"
    path.write_text(helper + "fn main() {\n" + "\n".join(checks) + "\n}")
    rustc = shutil.which("rustc")
    assert rustc
    subprocess.run([rustc, "--edition=2024", "-Awarnings", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
if not any(generated.iterdir()):
    generated.rmdir()
print(f"{len(vectors)} storage cases matched isolated Rust and SQLite; {len(seeds)} mounted queue budgets matched independent SQLite.")
