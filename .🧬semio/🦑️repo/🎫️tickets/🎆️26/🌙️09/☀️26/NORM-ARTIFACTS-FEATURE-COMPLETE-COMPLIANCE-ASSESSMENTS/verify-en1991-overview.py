import importlib.util
import json
import sqlite3
import sys
from pathlib import Path


def main():
    generator, trace, rust, fixture = map(Path, sys.argv[1:])
    document = json.loads(trace.read_text())
    expected = json.loads(fixture.read_text())
    db = sqlite3.connect(":memory:")
    actual = db.execute("""
        SELECT json_extract(part.value, '$.part'), count(*)
        FROM json_each(?, '$.sections') AS part
        JOIN json_each(?, '$.items') AS item
          ON substr(json_extract(item.value, '$.id'), 1, instr(json_extract(item.value, '$.id'), '.') - 1) =
            'E' || replace(json_extract(part.value, '$.part'), '-', '')
        GROUP BY part.key ORDER BY part.key
    """, [json.dumps(document)] * 2).fetchall()
    assert [list(row) for row in actual] == expected, actual
    assert sum(count for _, count in actual) == len(document["specIds"])
    spec = importlib.util.spec_from_file_location("trace_codegen", generator)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    assert rust.read_text() == module.render_rust(document)
    for mutation in (lambda sections: sections.append(sections[0]), lambda sections: sections.pop(0), lambda sections: sections[0]["specIds"].reverse()):
        change = json.loads(json.dumps(document))
        mutation(change["sections"])
        try:
            module.render_rust(change)
        except ValueError:
            continue
        raise AssertionError("Invalid part partition accepted")
    print(f"SQLite reproduced {len(actual)} ordered parts and {sum(count for _, count in actual)} trace rows")


if __name__ == "__main__":
    main()
