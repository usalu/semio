"""🔎 Independently derive immutable Stage admission and receipt verdicts in SQLite."""

import hashlib
import json
from pathlib import Path
import sqlite3

stage = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run")
inputs = stage / "🔒️lock/🧪️tests"
policy = json.loads((stage / "🧬️schema/🔣️.json").read_bytes())["definitions"]["NativeCompiler"]["const"]
requests = json.loads((inputs / "ingress.json").read_bytes())["cases"]
requests = [row for row in requests if "--" in row["arguments"]
            and row["arguments"][row["arguments"].index("--") + 1] in policy["commands"]]
receipts = json.loads((inputs / "compiler.json").read_bytes())
sources = json.loads((inputs / "compiler-source.json").read_bytes())

with sqlite3.connect(":memory:") as database:
    for row in requests:
        args = row["arguments"][row["arguments"].index("--") + 2:]
        command = row["arguments"][row["arguments"].index("--") + 1]
        selectors = policy["targetSelection"]
        groups = selectors["groups"] + (selectors["testOnly"] if command == "test" else [])
        admitted, chosen = database.execute("""
          WITH words AS (
            SELECT key AS position, value AS word, lag(value) OVER (ORDER BY key) AS preceding,
                   lead(value) OVER (ORDER BY key) AS following
            FROM json_each(?1)
          ), named AS (
            SELECT value FROM json_each(?6)
          ), options AS (
            SELECT *, (
              word IN (SELECT value FROM json_each(?5)) OR word IN (SELECT value FROM named)
              OR EXISTS (SELECT 1 FROM named WHERE instr(word, value||'=')=1 AND length(word)>length(value)+1)
              OR (preceding IN (SELECT value FROM named) AND word<>'' AND substr(word,1,1)<>'-')
            ) AS target
            FROM words WHERE coalesce(preceding,'') <> '--manifest-path'
          ), owners AS (
            SELECT CASE word WHEN '--manifest-path' THEN following ELSE substr(word,17) END AS path
            FROM words WHERE word='--manifest-path' OR word LIKE '--manifest-path=%'
          ), flags AS (
            SELECT word FROM options WHERE target IS NOT TRUE AND word<>'--manifest-path' AND word NOT LIKE '--manifest-path=%'
          )
          SELECT (SELECT count(*) FROM owners)<=1
            AND NOT EXISTS (SELECT 1 FROM owners WHERE path IS NULL OR path LIKE '/%' OR
                 instr('/'||path||'/','/../') OR instr('/'||path||'/','/./') OR instr(path,'//') OR
                 instr(path, char(92)) OR instr(path, ':') OR (path<>?4 AND path NOT LIKE '%/'||?4))
            AND NOT EXISTS (SELECT word FROM options WHERE word IN (SELECT value FROM json_each(?5))
                            GROUP BY word HAVING count(*)>1)
            AND EXISTS (
              SELECT 1 FROM json_each(json_array(json(?2),json(?3))) AS form
              WHERE (SELECT count(*) FROM flags)=json_array_length(form.value)
                AND NOT EXISTS (SELECT 1 FROM json_each(form.value) WHERE value NOT IN (SELECT word FROM flags))
            ),
            (SELECT json_group_array(word) FROM (SELECT word FROM options WHERE target ORDER BY position))
        """, (json.dumps(args), json.dumps(policy["immutableOffline"]), json.dumps(policy["equivalent"]),
              policy["manifest"], json.dumps(groups), json.dumps(selectors["named"]))).fetchone()
        assert bool(admitted) == (row["selection"] is not None), row["name"]
        if "compilerArgv" in row:
            assert [command, *policy["immutableOffline"], *json.loads(chosen),
                    "--manifest-path", "held/Cargo.toml"] == row["compilerArgv"], row["name"]
    for row in receipts:
        status, calls = database.execute("""
            SELECT CASE WHEN ?1<>'original' THEN 'declined' WHEN ?2='cancel' THEN 'cancelled'
                        WHEN ?2='swap' THEN 'failed' ELSE 'passed' END,
                   (?1='original' AND ?2<>'cancel')
        """, (row["lock"], row["event"])).fetchone()
        assert (status, calls) == (row["status"], row["calls"]), row["name"]
    for row in sources:
        original = hashlib.sha256(b"pub fn evidence() {}").hexdigest()
        claimed = {"original":original, "wrong":"e" * 64, None:None}[row["base"]]
        status, calls = database.execute("""
            SELECT CASE WHEN ?1 IS NOT ?3 THEN 'declined' WHEN ?2='compile' THEN 'passed' ELSE 'failed' END,
                   (?1 IS ?3)
        """, (claimed, row["event"], original)).fetchone()
        assert (status, calls) == (row["status"], row["calls"]), row["name"]
print(f"SQLite agrees on {len(requests)} immutable Stage selections and {len(receipts) + len(sources)} custody outcomes")
