"""Compare exact scalar rectangle counts with SQLite range queries."""
from pathlib import Path
import random
import sqlite3
import subprocess
import sys

ticket = Path(sys.argv[1])
output = ticket / "🗑️generated" / "compact-spans"
fixture = output / "scalar-rectangle-law.rs"
fixture.write_text(r'''
#[path="scalar-rectangle-oracle.rs"] mod implementation;
use implementation::ScalarRectangleIndex;
use std::io::Read;

fn main() {
    assert!(ScalarRectangleIndex::from_ordered(&[(0, 0), (0, 0)]).is_none());
    assert!(ScalarRectangleIndex::from_ordered(&[(1, 0), (0, 1)]).is_none());
    assert!(ScalarRectangleIndex::from_ordered(&[(0, 16384)]).is_none());
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let mut words = input.split_whitespace().map(|x| x.parse::<u32>().unwrap());
    while let Some(cells) = words.next() {
        let q = words.next().unwrap();
        let data: Vec<_> = (0..cells).map(|_| (words.next().unwrap(), words.next().unwrap() as u16)).collect();
        let index = ScalarRectangleIndex::from_ordered(&data).unwrap();
        for _ in 0..q {
            let query: [u32; 4] = std::array::from_fn(|_| words.next().unwrap());
            println!("{}", index.count(query[0], query[1], query[2], query[3]));
        }
    }
}
''')
compiler = next((Path.home()/".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc"))
binary = output.resolve() / "scalar-rectangle-law"
subprocess.run([compiler, "--crate-name", "scalar_rectangle_law", "--edition=2021", "-O", fixture, "-o", binary], check=True)

rng = random.Random(12)
sets = [[],[(1_048_575,16_383)]]
for size in [1,63,64,65,127,128,129,1_023,1_024,16_383,16_384]:
    sets.append([(index // 128, index % 128) for index in range(size)])
    sets.append([(0, col) for col in range(size)])
for _ in range(32):
    selected = set()
    for row in sorted(rng.sample(range(10000), rng.randrange(1,63))):
        for col in range(rng.randrange(1,81)):
            if rng.randrange(3) != 0:
                selected.add((row,col))
    sets.append(sorted(selected))

with sqlite3.connect(":memory:") as sql:
    sql.execute("create table scalar(row integer, col integer, primary key(row,col)) without rowid")
    stdin = []
    expected = []
    for cells in sets:
        sql.execute("delete from scalar")
        sql.executemany("insert into scalar values (?,?)", cells)
        queries = [(0,0,2**32-1,2**32-1), (0,0,0,0), (0,16383,2**32-1,16383), (0,16384,10,2**32-1), (10,9,3,7)]
        for _ in range(63):
            r1,r2 = sorted((rng.randrange(10000),rng.randrange(10000)))
            c1,c2 = sorted((rng.randrange(16385),rng.randrange(16385)))
            queries.append((r1,c1,r2,c2))
        for row,col in rng.sample(cells, min(5,len(cells))):
            queries.append((row,col,row,col))
        stdin.append(f"{len(cells)} {len(queries)}")
        stdin.extend(f"{row} {col}" for row,col in cells)
        for t,l,b,r in queries:
            stdin.append(f"{t} {l} {b} {r}")
            expected.append(sql.execute("select count(*) from scalar where row between ? and ? and col between ? and ?",(t,b,l,r)).fetchone()[0])
result = subprocess.run([binary],input="\n".join(stdin),capture_output=True,check=True,text=True)
assert [int(line) for line in result.stdout.splitlines()] == expected
print(f"{len(expected)} scalar rectangle counts match SQLite, including 16,384 cells and word boundaries")
