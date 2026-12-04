"""🏥 Compare native fleet compile health with the owned reference and a SQLite oracle."""
import copy
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).parent.resolve()
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
fixture_at = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏥️compile-health/📥️read/🧪️tests/🔣️.json"
model = json.loads(fixture_at.read_text())
reference, native = map(Path, sys.argv[1:3])

with sqlite3.connect(":memory:") as sql:
    sql.executescript("""
    CREATE TABLE records(origin TEXT, published INTEGER, revision TEXT, revised INTEGER, planned INTEGER,
        ok INTEGER, broken INTEGER, blocked INTEGER);
    CREATE TABLE jobs(revision TEXT, id TEXT, state TEXT);
    CREATE TABLE rows(revision TEXT, published INTEGER, name TEXT, family TEXT, value TEXT);
    """)
    for record in model["records"]:
        revision = record["revision"]
        sql.execute("INSERT INTO records VALUES (?,?,?,?,?,?,?,?)", (
            record["origin"], record["atMs"], revision["id"], revision["atMs"], record["planned"],
            *(record["counts"][key] for key in ("ok", "broken", "blocked"))))
        sql.executemany("INSERT INTO jobs VALUES (?,?,?)", (
            (revision["id"], job["id"], job["state"]) for job in record["jobs"]))
        sql.executemany("INSERT INTO rows VALUES (?,?,?,?,?)", (
            (revision["id"], record["atMs"], row["crate"], row["family"], json.dumps(row)) for row in record["rows"]))
    selected, = sql.execute("SELECT revision FROM records ORDER BY revised DESC, revision DESC LIMIT 1").fetchone()
    planned, ok, broken, blocked = sql.execute(
        "SELECT MAX(planned), SUM(ok), SUM(broken), SUM(blocked) FROM records WHERE revision=?", (selected,)).fetchone()
    totals = dict(sql.execute("""
    SELECT state, count(DISTINCT id) FROM jobs WHERE revision = :selected
    AND (state='done' OR id NOT IN (SELECT id FROM jobs WHERE revision=:selected AND state='done'))
    GROUP BY state
    """, {"selected": selected}))
    values = sql.execute("""
    SELECT value FROM (SELECT value, name, family, row_number() OVER
        (PARTITION BY name, family ORDER BY published DESC) AS winner FROM rows WHERE revision = ?)
    WHERE winner=1 ORDER BY json_extract(value,'$.status') DESC, name, family
    """, (selected,))
    assert selected == model["expected"]["revision"]["id"]
    assert dict(planned=planned, **totals) == model["expected"]["jobs"]
    assert dict(ok=ok, broken=broken, blocked=blocked) == model["expected"]["counts"]
    assert [json.loads(value) for value, in values] == model["expected"]["rows"]

def call(binary, language, flags, store):
    env = dict(os.environ, SEMIO_REPO_PROFILE="1")
    if store is not None:
        env["SEMIO_FLEET_STORE_ROOT"] = str(store)
    command = [binary, f"--lang={language}", "fleet", "status", "--section", "health", *flags]
    start = time.monotonic_ns()
    result = subprocess.run(command, cwd=root, env=env, text=True, capture_output=True, timeout=9)
    elapsed = (time.monotonic_ns() - start) / 1e6
    trace = result.stderr.splitlines()
    diagnostic = "\n".join(line for line in trace if not line.startswith("#") and "\t" not in line)
    return (result.returncode, result.stdout, diagnostic), elapsed, result.stderr

def strip_clocks(report):
    report.pop("atMs", None)
    if "health" in report["sections"]:
        health = report["sections"]["health"]
        health.pop("atMs")
        for origin in health["origins"]:
            origin.pop("ageSeconds")
    return report

def recent(record, difference):
    updated = copy.deepcopy(record)
    for key in ("atMs", "startedAtMs"):
        updated[key] += difference
    updated["revision"]["atMs"] += difference
    for job in updated["jobs"]:
        job["atMs"] += difference
    for row in updated["rows"]:
        row["sinceMs"] += difference
        if "blame" in row:
            blame = row["blame"]
            blame["fromMs"] += difference
            blame["toMs"] += difference
            for candidate in blame["candidates"]:
                candidate["atMs"] += difference
    return updated

artifact = ticket / "🗑️generated"
with tempfile.TemporaryDirectory(dir=artifact, prefix="fh-") as directory:
    store = Path(directory)
    shift = time.time_ns() // 1_000_000 - model["clock"]
    for input_ in model["records"]:
        record = recent(input_, shift)
        board = store / "v1" / "origins" / record["origin"] / "compile-health.json"
        board.parent.mkdir(parents=True)
        board.write_text(json.dumps(record))
    bad = store / "v1/origins/g1-bad/compile-health.json"
    bad.parent.mkdir()
    bad.write_text('{"version":1,"origin":"g1-bad"}')
    samples = []
    for language in ("en", "de"):
        for flags in (["--json"], ["--limit", "1"], ["--limit=20"]):
            before, old_ms, old_trace = call(reference, language, flags, store)
            after, new_ms, new_trace = call(native, language, flags, store)
            assert before[0] == after[0] == 0, (before, after)
            assert before[2] == after[2] == "", (before, after)
            if "--json" in flags:
                old, new = map(lambda sample: strip_clocks(json.loads(sample[1])), (before, after))
                assert old == new, (old, new)
                board = new["sections"]["health"]
                assert board["jobs"] == model["expected"]["jobs"]
                assert board["counts"] == model["expected"]["counts"]
                assert [row["origin"] for row in board["origins"]] == model["expected"]["origins"]
            else:
                assert before[1] == after[1], (before, after)
            assert "tool.fleet" in old_trace and "tool.fleet" not in new_trace, (old_trace, new_trace)
            samples.append((language, flags, round(old_ms, 1), round(new_ms, 1)))
    missing = store / "missing"
    for language in ("en", "de"):
        before, _, _ = call(reference, language, ["--json"], missing)
        after, _, _ = call(native, language, ["--json"], missing)
        assert before[0] == after[0] == 1, (before, after)
        assert before[2] == after[2] != "", (before, after)
        assert strip_clocks(json.loads(before[1])) == strip_clocks(json.loads(after[1]))
    for sample in samples:
        print(sample)

before, old_ms, old_trace = call(reference, "en", ["--json"], None)
after, new_ms, new_trace = call(native, "en", ["--json"], None)
assert before[0] == after[0], (before, after)
assert before[2] == after[2], (before, after)
assert strip_clocks(json.loads(before[1])) == strip_clocks(json.loads(after[1])), (before, after)
assert "tool.fleet" in old_trace and "tool.fleet" not in new_trace, (old_trace, new_trace)
print(f"live host matching exit, stdout document, and diagnostic: {old_ms:.1f} -> {new_ms:.1f} ms")
