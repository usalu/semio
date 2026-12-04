#!/usr/bin/env python3
"""🧪️ Compares the native Process progress verdict with an independent SQLite decision."""

import json
from pathlib import Path
import runpy
import sqlite3


def main():
    root = Path(__file__).resolve().parent
    cases = json.loads((root / "process-progress-native-cases.json").read_text(encoding="utf-8"))
    verified = runpy.run_path(str(root / "run-process-progress-native.py"))["verified_progress"]
    with sqlite3.connect(":memory:") as database:
        for case in cases:
            actual = verified(case["exit"], "\n".join(case["lines"]) + "\n")
            oracle, = database.execute("""
                WITH lines AS (SELECT value AS line FROM json_each(?1)),
                digests AS (
                    SELECT substr(line, 43, length(line) - 50) AS digest
                    FROM lines
                    WHERE line GLOB 'Result is bound to source snapshot sha256:* (root).'
                )
                SELECT ?2 = 0
                    AND EXISTS (SELECT 1 FROM lines WHERE line LIKE 'test %process_workpiece_progress_exposes_exact_localized_cancellation ... ok')
                    AND EXISTS (SELECT 1 FROM lines WHERE line LIKE 'test result: ok. 1 passed; 0 failed;%')
                    AND EXISTS (SELECT 1 FROM digests WHERE length(digest) BETWEEN 12 AND 64 AND digest NOT GLOB '*[^0-9a-f]*')
                    AND NOT EXISTS (SELECT 1 FROM lines WHERE instr(line, 'Every file is a complete version, but the set may mix two moments.') > 0)
            """, (json.dumps(case["lines"]), case["exit"])).fetchone()
            if actual != case["expected"] or bool(oracle) != case["expected"]:
                raise AssertionError(f"{case['name']}: got {actual}, SQLite {bool(oracle)}, expected {case['expected']}")
    print(f"Verified {len(cases)} coherent Process progress cases against SQLite")


if __name__ == "__main__":
    main()
