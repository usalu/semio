from pathlib import Path
import json
import sqlite3

output = Path(__file__).parent / "🗑️generated"
table = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table")
ui = Path("🧰️framework/🔨️modules/🖱️ui")
keyboard = ui / "🎯️targets/🧊️wgpu/⚡️events/table-keyboard.rs"
fixture = ui / "🧪️tests/🧫️fixtures/📊️table-keyboard/🔣️.json"

database = sqlite3.connect(":memory:")
axes = [line.split("\t") for line in (table / "frozen-axis-fixtures.tsv").read_text().splitlines()]
for name, *fields in axes:
    total, frozen, offset, length, *expected = map(int, fields)
    result = database.execute("""
        WITH band AS (
          SELECT min(?2, ?1) AS fixed_end, max(min(?3, ?1), min(?2, ?1)) AS scroll_start
        )
        SELECT 0, fixed_end, scroll_start, max(scroll_start, min(?1, ?3 + ?4)) FROM band
    """, (total, frozen, offset, length)).fetchone()
    assert result == tuple(expected), (name, result, expected)

cases = json.loads(fixture.read_text())
vectors = []
for case in cases:
    result = database.execute("""
        WITH p AS (SELECT json(?) AS d), k AS (
          SELECT
            d->>'key' AS key, d->>'row' AS r, d->>'column' AS c, d->>'rows' AS nr, d->>'columns' AS nc,
            d->>'end' AS endpoint,
            coalesce(d->>'ctrl', 0) OR coalesce(d->>'meta', 0) AS command_key,
            coalesce(d->>'dirty', 0) OR coalesce(d->>'composing', 0) OR coalesce(d->>'shift', 0) OR coalesce(d->>'alt', 0) AS busy,
            d->>'caret' = 0 AND d->>'anchor' = 0 AS at_start,
            d->>'caret' = d->>'length' AND d->>'anchor' = d->>'length' AS at_end
          FROM p
        )
        SELECT CASE
          WHEN busy OR NOT (r BETWEEN 0 AND nr-1 AND c BETWEEN 0 AND nc-1) THEN NULL
          WHEN command_key AND key = 'Home' THEN json_array(0, 0)
          WHEN command_key AND key = 'End' AND endpoint->>0 BETWEEN 0 AND nr-1 AND endpoint->>1 BETWEEN 0 AND nc-1 THEN endpoint
          WHEN command_key THEN NULL
          WHEN key = 'ArrowUp' THEN json_array(max(r-1, 0), c)
          WHEN key = 'ArrowDown' THEN json_array(min(r+1, nr-1), c)
          WHEN key = 'ArrowLeft' AND at_start THEN json_array(r, max(c-1, 0))
          WHEN key = 'ArrowRight' AND at_end THEN json_array(r, min(c+1, nc-1))
        END FROM k
    """, (json.dumps(case),)).fetchone()[0]
    assert (json.loads(result) if result is not None else None) == case["target"], case

    def option(value):
        return "None" if value is None else f"Some(({value[0]}, {value[1]}))"

    fields = [f"key: {json.dumps(case['key'])}"]
    fields.extend(f"{name}: {case[name]}" for name in ("row", "column", "rows", "columns", "caret", "anchor", "length"))
    fields.extend(f"{name}: {str(case.get(name, False)).lower()}" for name in ("ctrl", "meta", "shift", "alt", "dirty", "composing"))
    fields.append(f"end: {option(case.get('end'))}")
    vectors.append("    assert_eq!(table_key_target(TableKeyInput { " + ", ".join(fields) + " }), " + option(case["target"]) + ");")

def mount(name, path):
    return f"#[path = {json.dumps(str(path.resolve()), ensure_ascii=False)}]\nmod {name};\n"

(output / "frozen-axis-rust-test.rs").write_text(mount("frozen_axis", table / "frozen-axis.rs") + mount("frozen_axis_test", table / "frozen-axis-test.rs"))
(output / "table-keyboard-rust-probe.rs").write_text(mount("table_keyboard", keyboard) + "use table_keyboard::{TableKeyInput, table_key_target};\nfn main() {\n" + "\n".join(vectors) + "\n}\n")
print(f"SQLite agrees with {len(axes)} window bands and {len(cases)} table key cases.")
