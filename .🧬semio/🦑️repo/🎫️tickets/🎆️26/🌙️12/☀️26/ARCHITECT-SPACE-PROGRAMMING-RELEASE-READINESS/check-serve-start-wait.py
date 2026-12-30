"""🔎 Checks the actual native start observation branch against neutral wait vectors."""
import json
import re
import sqlite3
import sys
from pathlib import Path

source, fixture, output = map(Path, sys.argv[1:])
rows = json.loads(fixture.read_text())
sql = """
WITH observations AS (
 SELECT key AS index_, value AS observation
 FROM json_each(:observations)
 WHERE value NOT IN ('building','would-block')
)
SELECT coalesce((SELECT CASE WHEN observation='ready' THEN 0 ELSE 1 END
                 FROM observations ORDER BY index_ LIMIT 1),3),
       coalesce((SELECT min(index_) + 1 FROM observations),json_array_length(:observations))
"""
with sqlite3.connect(":memory:") as db:
    for row in rows:
        assert db.execute(sql, {"observations": json.dumps(row["observations"])}).fetchone() == (row["result"], row["observed"]), row
body = source.read_text()
match = re.search(r"        generation = match (?:native_supervisor::observe_generation\(directory\)|observe\(directory\)) \{\n[\s\S]+?\n        };", body)
assert match is not None
branch = match[0]
branch = branch.replace("native_supervisor::observe_generation(directory)", "observation").replace("observe(directory)", "observation")
branch = branch.replace("unproven(language, &start.name)", "(1, observed)")
cases = "\n".join(
    f'assert_eq!(run(&[{", ".join(json.dumps(x) for x in row["observations"])}]), ({row["result"]}, {row["observed"]}), {json.dumps(row["name"])});' for row in rows
)
code = """use std::io;
struct Generation { identity: String, ready: bool }
fn run(observations: &[&str]) -> (i32, usize) {
    let identity = "exact".to_owned();
    for (index, kind) in observations.iter().copied().enumerate() {
        let observed = index + 1;
        let observation = match kind {
            "building" => Ok(Generation { identity: identity.clone(), ready: false }),
            "ready" => Ok(Generation { identity: identity.clone(), ready: true }),
            "foreign" => Ok(Generation { identity: "different".to_owned(), ready: true }),
            "would-block" => Err(io::Error::from(io::ErrorKind::WouldBlock)),
            "denied" => Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            _ => Err(io::Error::from(io::ErrorKind::NotFound)),
        };
        let generation;
""" + branch + """
        if generation.ready { return (0, observed); }
    }
    (3, observations.len())
}
fn main() {
""" + cases + """
}
"""
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(code)
