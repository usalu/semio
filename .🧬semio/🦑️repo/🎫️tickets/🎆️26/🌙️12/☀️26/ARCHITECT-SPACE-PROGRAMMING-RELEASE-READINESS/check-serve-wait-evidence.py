"""👁️ Compares native wait observation confirmation against a neutral SQLite oracle."""
import json
import re
import sqlite3
import sys
from pathlib import Path

source, fixture, output = map(Path, sys.argv[1:])
vectors = json.loads(fixture.read_text())
sql = """
WITH samples AS (
 SELECT cast(key AS integer) AS position, json_extract(value,'$[0]') AS elapsed,
        json_extract(value,'$[1]') AS evidence
 FROM json_each(:samples)
), ordered AS (
 SELECT position, elapsed, evidence, max(CASE WHEN evidence <> 'unknown' THEN position ELSE -1 END)
     OVER (ORDER BY position ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) AS prior
 FROM samples
)
SELECT min(s.position)
FROM ordered s LEFT JOIN samples first ON first.position=s.prior + 1
WHERE s.evidence IN ('terminal','ready') OR (s.evidence='unknown' AND s.elapsed-first.elapsed>=:grace)
"""
with sqlite3.connect(":memory:") as db:
    for row in vectors["cases"]:
        samples = row["samples"]
        expected = db.execute(sql, {"samples": json.dumps(samples), "grace": vectors["graceMilliseconds"]}).fetchone()[0]
        assert expected == row["returned"], row
body = source.read_text()
match = re.search(r"fn confirmed_wait_observation\([\s\S]+?\n\}", body)
if match is None:
    assert "if matches!(record.phase(), Phase::Ready | Phase::Failed | Phase::Stopped)" in body
    observation = "fn confirmed_wait_observation(_: bool, _: &mut Option<Instant>, _: Instant, _: Duration) -> bool { true }"
else:
    observation = match[0]
    assert "record.as_ref().is_some_and(Record::synthesized_end)" in body
calls = []
for row in vectors["cases"]:
    samples = ", ".join(f'({at},{json.dumps(value)})' for at, value in row["samples"])
    expected = "None" if row["returned"] is None else f"Some({row['returned']})"
    calls.append(f'assert_eq!(run(&[{samples}], {vectors["graceMilliseconds"]}), {expected}, {json.dumps(row["name"])});')
result = """use std::time::{Duration, Instant};
""" + observation + """
fn run(samples: &[(u64,&str)], grace_ms: u64) -> Option<usize> {
    let first = Instant::now();
    let mut pending = None;
    for (index, (at, evidence)) in samples.iter().copied().enumerate() {
        let may_report = confirmed_wait_observation(evidence=="unknown", &mut pending, first+Duration::from_millis(at), Duration::from_millis(grace_ms));
        if may_report && matches!(evidence, "ready" | "terminal" | "unknown") { return Some(index); }
    }
    None
}
fn main() {
""" + "\n".join(calls) + """
}
"""
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(result)
