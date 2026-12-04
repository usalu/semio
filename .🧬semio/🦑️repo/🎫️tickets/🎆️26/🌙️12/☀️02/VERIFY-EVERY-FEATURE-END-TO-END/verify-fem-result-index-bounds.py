import json
import pathlib
import sqlite3
import sys


def main():
    source = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
    with sqlite3.connect(":memory:") as db:
        rows = db.execute("""
            WITH fixture AS (
              SELECT json_extract(value, '$.id') AS id,
                     json_extract(value, '$.mode') AS mode,
                     json_extract(value, '$.index') AS requested,
                     json_extract(value, '$.modalCount') AS modal_count,
                     json_extract(value, '$.bucklingCount') AS buckling_count,
                     json_extract(value, '$.expected') AS expected
              FROM json_each(?, '$.supportedIndices')
            )
            SELECT id, expected,
              CASE mode
                WHEN 'static' THEN requested
                WHEN 'modal' THEN min(requested, max(0, modal_count - 1))
                WHEN 'buckling' THEN min(requested, max(0, buckling_count - 1))
              END AS observed
            FROM fixture
        """, (source,)).fetchall()
    if not rows:
        raise AssertionError("The authored fixture has no cases")
    for case, expected, observed in rows:
        if observed != expected:
            raise AssertionError(f"{case}: SQLite returned {observed}, expected {expected}")
        print(f"{case}: {observed}")


if __name__ == "__main__":
    main()
