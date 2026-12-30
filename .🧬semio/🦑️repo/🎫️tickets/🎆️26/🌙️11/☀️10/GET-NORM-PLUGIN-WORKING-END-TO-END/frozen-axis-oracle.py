import json
import os
import sqlite3
import subprocess
import sys
from pathlib import Path


owner, fixture, generated = (Path(value).resolve() for value in sys.argv[1:4])
cases = json.loads(fixture.read_text(encoding="utf-8"))
database = sqlite3.connect(":memory:")
geometry = """
WITH RECURSIVE
    dimensions(total, frozen, offset, count) AS (VALUES (?, ?, ?, ?)),
    positions(i) AS (SELECT 0 WHERE (SELECT total FROM dimensions) > 0 UNION ALL
        SELECT i + 1 FROM positions WHERE i + 1 < (SELECT total FROM dimensions))
SELECT i FROM positions, dimensions
WHERE i < frozen OR (i >= frozen AND i >= offset AND i < max(frozen, offset) + count)
ORDER BY i
"""
rust_cases = []
for inputs, span, expected in cases:
    assert [row[0] for row in database.execute(geometry, inputs)] == expected, inputs
    total, frozen, offset, count = inputs
    start = min(total, max(frozen, offset))
    assert span == [start, min(total, start + count)], inputs
    rust_cases.append(f"    ({inputs!r}, {span!r}, &{expected!r}),")

harness = generated / "frozen-axis-oracle.rs"
binary = generated / ("frozen-axis-oracle.exe" if os.name == "nt" else "frozen-axis-oracle")
harness.write_text(
    f"#[path = {json.dumps(str(owner), ensure_ascii=False)}] mod owner;\n"
    "const CASES: &[([usize; 4], [usize; 2], &[usize])] = &[\n"
    + "\n".join(rust_cases)
    + "\n];\n"
    + "fn main() {\n"
    + "    for &([total, frozen, offset, count], [start, end], expected) in CASES {\n"
    + "        let axis = owner::FrozenAxis::new(total, frozen, offset, count);\n"
    + "        assert_eq!(axis.scroll, start..end);\n"
    + "        assert_eq!(axis.len(), expected.len());\n"
    + "        assert_eq!(axis.is_empty(), expected.is_empty());\n"
    + "        assert!(axis.indices().eq(expected.iter().copied()));\n"
    + "    }\n"
    + "    let axis = owner::FrozenAxis::new(usize::MAX, 1, usize::MAX - 2, usize::MAX);\n"
    + "    assert_eq!(axis.scroll, usize::MAX - 2..usize::MAX);\n"
    + "    assert_eq!(axis.len(), 3);\n"
    + "    assert!(axis.indices().eq([0, usize::MAX - 2, usize::MAX - 1]));\n"
    + "}\n",
    encoding="utf-8",
)
subprocess.run([sys.argv[4], "--edition=2024", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"SQLite and actual Rust matched {len(cases)} cases, plus machine-word bounds in Rust.")
