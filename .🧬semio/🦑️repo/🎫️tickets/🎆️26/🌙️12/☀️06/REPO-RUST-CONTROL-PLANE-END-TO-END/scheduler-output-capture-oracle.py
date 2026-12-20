import json
import sqlite3
import sys
from pathlib import Path


fixture = json.loads(Path(sys.argv[1]).read_text())
count = fixture["rowsPerStream"]
inputs = {
    "stdout": [f"noise {i}" for i in range(count * 3)] + ["latest stdout"],
    "stderr": ["Δ" * 900] * count + [fixture["error"]],
}
with sqlite3.connect(":memory:") as engine:
    engine.execute("create table diagnostics(source text, sequence integer, line text)")
    engine.executemany("insert into diagnostics values (?, ?, ?)", (
        (source, sequence, line)
        for source, lines in inputs.items()
        for sequence, line in enumerate(lines)
    ))
    selected = engine.execute("""
        with tails as (
            select source, sequence, line,
                   row_number() over tail as rows,
                   sum(length(cast(line as blob)) + 1) over tail as bytes
              from diagnostics
            window tail as (partition by source order by sequence desc)
        )
        select source, line from tails
         where rows <= ? and bytes <= ?
         order by source, sequence
    """, (count, fixture["bytesPerStream"])).fetchall()
    for source, lines in inputs.items():
        retained = [line for name, line in selected if name == source]
        assert len(retained) == fixture["expectedDiagnosticRows"][source]
        assert retained[-1] == lines[-1]
    print(f"SQLite selected {len(selected)} bounded UTF-8 diagnostic rows")
