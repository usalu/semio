import json
import os
import sqlite3
import subprocess
import sys
from pathlib import Path


owner, fixture, generated = (Path(value).resolve() for value in sys.argv[1:4])
cases = json.loads(fixture.read_text(encoding="utf-8"))
database = sqlite3.connect(":memory:")
materialize = """
WITH RECURSIVE visible(position) AS (
    SELECT 0 WHERE :mounted > 0 UNION ALL
    SELECT position + 1 FROM visible WHERE position + 1 < :mounted
), slots AS (
    SELECT position, CASE WHEN position < :fixed THEN position
        ELSE :offset + position - :fixed END AS logical FROM visible
)
SELECT logical FROM slots ORDER BY position
"""
rust_cases = []
for inputs, expected in cases:
    fixed, offset, mounted, total = inputs
    expanded = [row[0] for row in database.execute(materialize, dict(fixed=fixed, offset=offset, mounted=mounted))]
    valid = mounted >= fixed and fixed <= offset <= total
    valid = valid and len(set(expanded)) == len(expanded) and all(0 <= point < total for point in expanded)
    assert (expanded if valid else None) == expected, inputs
    expected_rust = "None" if expected is None else f"Some(&{expected!r})"
    rust_cases.append(f"    ({inputs!r}, {expected_rust}),")

harness = generated / "table-band-axis-oracle.rs"
binary = generated / ("table-band-axis-oracle.exe" if os.name == "nt" else "table-band-axis-oracle")
harness.write_text(
    f"#[path = {json.dumps(str(owner), ensure_ascii=False)}] mod owner;\n"
    "const CASES: &[([u32; 4], Option<&[u32]>)] = &[\n"
    + "\n".join(rust_cases)
    + "\n];\n"
    + "fn main() {\n"
    + "    for &([fixed, offset, mounted, total], expected) in CASES {\n"
    + "        let axis = owner::TableBandAxis::new(fixed, offset, mounted as usize, total);\n"
    + "        assert_eq!(axis.is_some(), expected.is_some());\n"
    + "        if let (Some(axis), Some(logical)) = (axis, expected) {\n"
    + "            for position in 0..=mounted {\n"
    + "                assert_eq!(axis.materialized_to_logical(position), logical.get(position as usize).copied());\n"
    + "            }\n"
    + "            for index in 0..=total {\n"
    + "                assert_eq!(axis.logical_to_materialized(index), logical.iter().position(|n| *n == index).map(|p| p as u32));\n"
    + "            }\n"
    + "        }\n"
    + "    }\n"
    + "    let axis = owner::TableBandAxis::new(1, u32::MAX - 1, 2, u32::MAX).unwrap();\n"
    + "    assert_eq!(axis.materialized_to_logical(1), Some(u32::MAX - 1));\n"
    + "    assert_eq!(axis.logical_to_materialized(u32::MAX - 1), Some(1));\n"
    + "    assert_eq!(axis.logical_to_materialized(u32::MAX), None);\n"
    + "    assert!(owner::TableBandAxis::new(1, u32::MAX - 1, 3, u32::MAX).is_none());\n"
    + "    assert!(owner::TableBandAxis::new(0, 0, usize::MAX, 1).is_none());\n"
    + "}\n",
    encoding="utf-8",
)
subprocess.run([sys.argv[4], "--edition=2024", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"SQLite and actual Rust matched {len(cases)} cases, plus machine-word bounds in Rust.")
