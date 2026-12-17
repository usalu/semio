"""Verify exact native scheduler routing and policy leaves with retained Rust artifacts."""

from hashlib import sha256
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

compiler, sdk, capsule, source, version = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
files = capsule / "files"
links = []
for name in ("serde", "serde_json", "semio_framework_schema_validator"):
    archive, = files.glob(f"lib{name}-*.rlib")
    for path in (archive.with_suffix(".rmeta"), archive):
        with path.open("rb") as stream:
            digest = sha256()
            for block in iter(lambda: stream.read(65536), b""):
                digest.update(block)
            assert not path.is_symlink() and digest.hexdigest() == roster[path.name]
        links.append(f"--extern={name}={path}")

for row in json.loads((source / "🧪️tests/🔣️routes.json").read_bytes()):
    with sqlite3.connect(":memory:") as db:
        actual, = db.execute("""
          WITH required(flag) AS (VALUES ('--tool'), ('--workers'), ('--graph-policy'), ('--language')),
          words AS (
            SELECT key AS position, value AS word, lag(value) OVER(ORDER BY key) AS previous,
                lead(value) OVER(ORDER BY key) AS following FROM json_each(:argv)
          ),
          flags AS (
            SELECT position, flag,
                CASE WHEN word=flag AND following NOT LIKE '-%' THEN following
                     WHEN word<>flag THEN substr(word,length(flag)+2) END AS value
            FROM words JOIN required ON word=flag OR substr(word,1,length(flag)+1)=flag||'='
          ),
          operands AS (
            SELECT * FROM words
            WHERE NOT EXISTS (SELECT 1 FROM flags WHERE flags.position=words.position)
            AND NOT (coalesce(previous,'') IN required AND word NOT LIKE '-%')
          ),
          selected AS (
            SELECT coalesce((SELECT value FROM flags WHERE flag='--tool' ORDER BY position DESC LIMIT 1),
                   json_extract(:env,'$.SEMIO_BUILD_TOOL'),'nx') AS tool,
                coalesce((SELECT value FROM flags WHERE flag='--workers' ORDER BY position DESC LIMIT 1),
                   json_extract(:env,'$.SEMIO_BUILD_WORKERS'),'') AS workers,
                coalesce((SELECT value FROM flags WHERE flag='--graph-policy' ORDER BY position DESC LIMIT 1),
                   json_extract(:env,'$.SEMIO_BUILD_GRAPH_POLICY'),'fresh') AS graph
          )
          SELECT CASE
            WHEN EXISTS (SELECT 1 FROM flags WHERE value IS NULL OR flag='--language' AND value NOT IN ('en','de')) THEN NULL
            WHEN tool NOT IN ('nx','semio','bazel') OR workers NOT IN ('','on','off') OR graph NOT IN ('fresh','current') THEN NULL
            WHEN (SELECT group_concat(word,' ') FROM (SELECT word FROM operands WHERE word<>'--json' ORDER BY position))
              NOT IN ('scheduler status','build scheduler status') THEN NULL
            ELSE EXISTS(SELECT 1 FROM operands WHERE word='--json') END
          FROM selected
        """, {"argv": json.dumps(row["args"]), "env": json.dumps(row.get("environment", {}))}).fetchone()
    assert actual == row["expected"], row


def unique(pairs):
    value = {}
    for key, item in pairs:
        if key in value:
            raise ValueError(f"duplicate member {key}")
        value[key] = item
    return value


contracts = json.loads((source / "🧪️tests/🔣️contracts.json").read_bytes())
for row in contracts:
    try:
        actual = json.loads(row["authored"], object_pairs_hook=unique) == row["compiled"]
    except ValueError:
        actual = False
    assert actual == row["expected"], row
print(f"SQLite route and Python JSON contract oracles agree ({len(contracts)} contract cases)", flush=True)

generated = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="scheduler-status-", dir=generated) as scratch:
    work = Path(scratch)
    modules = {
        "build_options": version / "build_options.rs",
        "status_route": source / "status_route.rs",
        "status_contract": source / "status_contract.rs",
        "status_tests": source / "🧪️tests/🦀️.rs",
    }
    wrapper = work / "law.rs"
    wrapper.write_text("".join(
        f"#[path = {json.dumps(str(path), ensure_ascii=False)}] mod {name};\n"
        for name, path in modules.items()
    ), encoding="utf-8")
    output = work / "law"
    env = dict(os.environ, SDKROOT=str(sdk), TMPDIR=scratch, TMP=scratch, TEMP=scratch,
               CARGO_MANIFEST_DIR=str(source / "📦️packages/🦀️rust"))
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    subprocess.run([compiler, "--edition=2024", "--test", wrapper, "-o", output,
                    f"-Ldependency={files}", *links, "-Zunstable-options",
                    "-Clinker-flavor=darwin-lld", f"-Clinker={target_lib.parent / 'bin/rust-lld'}"],
                   check=True, env=env)
    subprocess.run([output], check=True, env=env)
