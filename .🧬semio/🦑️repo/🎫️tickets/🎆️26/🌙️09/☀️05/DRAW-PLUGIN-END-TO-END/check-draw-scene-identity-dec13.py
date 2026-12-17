"""🧪 Compare the exact staged Rust scene index with SQLite BLOB semantics."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
batched = "--batched" in sys.argv
stage = generated / ("wgpu-mounted-draw-scene-identity-batched-dec13.zip" if batched else "wgpu-mounted-draw-scene-identity-dec13.zip")
expected_stage = ("0881b35f31edb3d63023274a712eb025361df3e5d563ddb2ac271d1e42ced6b5" if batched
                  else "8856cb3fb8f632e8b55edd8c4b40979ef3b1453a381a9b7b5e8f44787b93c1fc")
assert sha256(stage.read_bytes()).hexdigest() == expected_stage
with ZipFile(stage) as archive:
    manifest = json.loads(archive.read("stage.json"))
    path, = (name for name in manifest["outputs"] if name.endswith("🎬️scene/📋️prepare/🦀️.rs"))
    data = archive.read("tree/" + path)
    assert sha256(data).hexdigest() == manifest["outputs"][path]
    actual = data.decode()
    head = actual.index("const SCENE_ID_INDEX_LIMIT:")
    tail = actual.index("/// 🧱️ Inline bounded traversal", head)
    implementation = actual[head:tail]
    if not batched:
        assert implementation == (ticket / "draw-scene-identity-index-dec13.rs").read_text()

witness = r'''
use std::io::{BufRead, Write};

fn text(line: &str) -> String {
    let bytes = line.as_bytes().chunks_exact(2).map(|pair| {
        let value = std::str::from_utf8(pair).unwrap();
        u8::from_str_radix(value, 16).unwrap()
    }).collect();
    String::from_utf8(bytes).unwrap()
}

fn run(mut input: impl Iterator<Item = std::io::Result<String>>, out: &mut impl Write) {
    use std::cmp::Ordering;
    while let Some(header) = input.next() {
        let header = header.unwrap();
        let mut lengths = header.split_whitespace().map(|value| value.parse::<usize>().unwrap());
        let count = lengths.next().unwrap();
        let query_count = lengths.next().unwrap();
        let keys: Vec<String> = (&mut input).take(count).map(|line| text(&line.unwrap())).collect();
        let queries: Vec<String> = (&mut input).take(query_count).map(|line| text(&line.unwrap())).collect();
        let start = std::time::Instant::now();
        let mut index = SceneIdentityIndex::new();
        let mut sort_steps = 0;
        while !index.sorted(keys.len()) {
            index.advance(keys.len(), |position| &keys[position]);
            sort_steps += 1;
            assert!(sort_steps <= 700_000);
        }
        let positions: Vec<_> = (0..keys.len()).map(|slot| index.position(slot)).collect();
        let mut duplicate_steps = 0;
        let mut duplicates = 0;
        let mut comparison = SceneIdentityComparison::default();
        for pair in positions.windows(2) {
            loop {
                duplicate_steps += 1;
                if let Some(order) = comparison.advance(&keys[pair[0]], &keys[pair[1]]) {
                    duplicates += usize::from(order == Ordering::Equal);
                    break;
                }
            }
        }
        let mut lookup_steps = 0;
        let mut found = Vec::new();
        let mut search = SceneIdentitySearch::default();
        for query in &queries {
            let from = lookup_steps;
            loop {
                lookup_steps += 1;
                assert!(lookup_steps - from <= 768);
                match search.advance(&index, keys.len(), query, |position| &keys[position]) {
                    SceneIdentityMatch::Pending => {}
                    SceneIdentityMatch::Missing => {
                        found.push(-1);
                        break;
                    }
                    SceneIdentityMatch::Found(position) => {
                        found.push(position as i32);
                        break;
                    }
                }
            }
        }
        let indexed_us = start.elapsed().as_micros();
        let start = std::time::Instant::now();
        let old_duplicates = keys.iter().enumerate().filter(|(index, key)| keys[..*index].iter().any(|other| other == *key)).count();
        let old_lookups: Vec<_> = queries.iter().map(|query| keys.iter().position(|key| key == query)).collect();
        let linear_us = start.elapsed().as_micros();
        assert_eq!(old_duplicates, duplicates);
        assert!(found.iter().zip(old_lookups).all(|(&result, baseline)| {
            if result == -1 { return baseline.is_none(); }
            baseline.is_some_and(|position| keys[result as usize] == keys[position])
        }));
        writeln!(out, "{{\"positions\":{positions:?},\"lookups\":{found:?},\"duplicates\":{duplicates},\"sort\":{sort_steps},\"verify\":{duplicate_steps},\"lookup\":{lookup_steps},\"indexed_us\":{indexed_us},\"linear_us\":{linear_us}}}").unwrap();
    }
}

fn main() {
    let input = std::io::stdin();
    let mut output = std::io::BufWriter::new(std::io::stdout());
    run(input.lock().lines(), &mut output);
}
'''

corpus = json.loads((ticket / "draw-scene-identity-cases-dec13.json").read_text())
cases = []
for seed in corpus["seeds"]:
    count = seed["nodes"]
    sequence = list(range(count))
    if seed["style"] == "reverse":
        sequence.reverse()
    if seed["style"] == "permuted":
        sequence = [(value * 173 + 77) % count for value in sequence]
    ids = ["x" * seed["prefixBytes"] + str(index).zfill(6) for index in sequence]
    references = [ids[position] for position in seed["references"]] + ["absent"]
    if additional := seed.get("additionalLookups"):
        references.extend(ids[(index * additional["stride"]) % count] for index in range(additional["count"]))

    if seed["style"] == "same-prefix":
        ids = ["α", "αb", "αbd", "αbc", "β", "ββ", "αa", "αa", "α😀", "😀a", "😀"]
        references = [ids[position] for position in seed["references"]] + ["αab"]
    cases.append((ids, references))
cases.extend((sample["ids"], sample["references"]) for sample in corpus["explicit"])

wire = "".join(f"{len(ids)} {len(queries)}\n" + "".join(value.encode().hex() + "\n" for value in ids + queries)
               for ids, queries in cases)
with TemporaryDirectory(prefix="scene-index-", dir=generated) as scratch:
    directory = Path(scratch)
    entry = directory / "index.rs"
    entry.write_text(implementation + witness)
    binary = directory / "index"
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024",
                    "-Copt-level=2", str(entry), "-o", str(binary)], check=True)
    records = [json.loads(row) for row in subprocess.check_output([str(binary)], input=wire, text=True).splitlines()]

with sqlite3.connect(":memory:") as oracle:
    oracle.execute("CREATE TABLE scene (position INTEGER PRIMARY KEY, key BLOB)")
    for (ids, queries), result in zip(cases, records, strict=True):
        oracle.execute("DELETE FROM scene")
        oracle.executemany("INSERT INTO scene VALUES (?, ?)", ((i, key.encode()) for i, key in enumerate(ids)))
        order = [row[0] for row in oracle.execute("SELECT position FROM scene ORDER BY key, position")]
        assert result["positions"] == order
        duplicates, = oracle.execute("SELECT count(*) - count(DISTINCT key) FROM scene").fetchone()
        assert result["duplicates"] == duplicates
        for query, answer in zip(queries, result["lookups"], strict=True):
            actual = {row[0] for row in oracle.execute("SELECT position FROM scene WHERE key = ?", (query.encode(),))}
            assert answer in (actual or {-1})
        print(json.dumps({"nodes": len(ids), "duplicate_keys": duplicates,
                          **{k: result[k] for k in ("sort", "verify", "lookup", "indexed_us", "linear_us")}}, sort_keys=True))
