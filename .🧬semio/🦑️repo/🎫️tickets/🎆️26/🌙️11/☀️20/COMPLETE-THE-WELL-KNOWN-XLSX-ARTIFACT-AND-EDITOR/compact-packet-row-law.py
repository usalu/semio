"""Compare compact row routing in the actual packet staging fixture with SQLite JSON rows."""
from pathlib import Path
import json
import random
import sqlite3
import subprocess
import sys

ticket = Path(sys.argv[1])
generated = ticket / "🗑️generated"
row_layout = generated / "native-json/separate/row-layout"
position = (generated / "compact-spans" / "packet-row-position.rs").resolve()
text = (row_layout / "staging-metrics-fixture.rs").read_text()
needle = "assert_eq!(layout.cell_count(),next);if let Some(cov)"
assert text.count(needle) == 1
call = """
    assert_eq!(layout.cell_count(),next);
    let mut route = packet_row_position::PacketRowPosition::default();
    let mut cached = 0;
    let mut positions = Vec::new();
    let cells = driver.issued_field(turn,HeaderKey::Cells,&effect(issuer,true)).unwrap().unwrap();
    for ordinal in 0..next {
        let denied = route.position(layout,&cells,ordinal,turn,&mut effect(issuer,false));
        assert_eq!(denied.work,0);
        assert!(matches!(denied.result.unwrap(),packet_row_position::RowPositionStep::Pending));
        for _ in 0..2 {
            match route.position(layout,&cells,ordinal,turn,&mut effect(issuer,true)).result.unwrap() {
                packet_row_position::RowPositionStep::Cached(_) => cached += 1,
                packet_row_position::RowPositionStep::Position{row,column,..} => {
                    let old = v.get(ordinal,turn,&mut effect(issuer,true)).result.unwrap().0.unwrap().position();
                    assert_eq!((row as usize,column as usize),old);
                    positions.push(format!("{row}:{column}"));
                    break;
                }
                _ => panic!("a fully funded position failed"),
            }
        }
    }
    assert_eq!(positions.len(),next);
    assert_eq!(cached,layout.len());
    println!("ROW-POS {}",positions.join(","));
    if let Some(cov)
"""
text = text.replace(needle, call)
text += f'\n#[path = "{position}"] mod packet_row_position;\n'
fixture = row_layout / "compact-row-fixture.rs"
fixture.write_text(text)
compiler = next((Path.home()/".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc"))
binary = row_layout / "compact-row-law"
subprocess.run([compiler, "--crate-name", "compact_row_position", "--edition=2021", fixture, "-o", binary], check=True)

rng = random.Random(109)
rows = [[[1,False],[None]]]
for _ in range(90):
    lengths = [rng.randrange(10) for _ in range(rng.randrange(1,21))]
    if any(lengths):
        rows.append([[None] * width for width in lengths])
# Keep the already exercised initial cancellation frontier dense.
q = sqlite3.connect(":memory:")
cases = [(json.dumps({"cells": row}, separators=(",",":")), page) for row in rows for page in [1, 7, 64]]
result = subprocess.run([binary.resolve()], input="".join(f"{page} 128 100000 {wire.encode().hex()}\n" for wire,page in cases),
    text=True, capture_output=True, check=True)
actual = [line.removeprefix("ROW-POS ") for line in result.stdout.splitlines() if line.startswith("ROW-POS ")]
assert len(actual) == len(cases), (len(actual), len(cases), result.stdout[:600],result.stderr[:600])
for coordinates, (wire, _) in zip(actual, cases):
    expected = q.execute(
        'select outer.key, inner.key from json_each(?,"$.cells") as outer cross join json_each(outer.value) as inner order by 1,2',
        (wire,)).fetchall()
    assert coordinates == ",".join(f"{row}:{col}" for row,col in expected)
print(f"{len(cases)} actual packet row routes agree with SQLite, with one paid lookup per occupied row")
