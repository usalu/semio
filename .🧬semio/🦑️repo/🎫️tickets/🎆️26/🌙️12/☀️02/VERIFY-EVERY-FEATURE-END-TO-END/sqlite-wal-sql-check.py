from contextlib import closing
from pathlib import Path
import json
import re
import shutil
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
root = Path.cwd()
owner = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🪶️sqlite/💽️sqlite-storage"
schema_source = (owner / "🧬️schema-and-connection/🦀️.rs").read_text(encoding="utf-8")
executor_source = (owner / "🧰️sqlite-executor/🦀️.rs").read_text(encoding="utf-8")
task_source = (owner / "📨️sqlite-task-executor/🦀️.rs").read_text(encoding="utf-8")
case = json.loads((ticket / "sqlite-wal-sql-cases.json").read_text(encoding="utf-8"))
def one(pattern, text):
    matches = list(set(re.findall(pattern, text, re.S)))
    if len(matches) != 1:
        raise ValueError(f"Expected one production SQL statement: {pattern}")
    return matches[0]
schema = one(r'const SCHEMA: &str = "\\\s*(.*?)";', schema_source)
stage = one(r'const STAGE_APPEND_SQL: &str = "([^"]+)";', schema_source)
append = one(r'const WAL_APPEND_STAGE_SQL: &str = "([^"]+)";', schema_source)
ensure = one(r'connection\.execute\("(INSERT OR IGNORE INTO db_io_stage [^"]+)"', executor_source)
create = one(r'connection\.execute\("(INSERT OR IGNORE INTO wal_segment [^"]+)"', task_source)
sealed = one(r'transaction\.query_row\("(SELECT sealed FROM wal_segment [^"]+)"', task_source)
length = one(r'transaction\.query_row\("(SELECT length\(bytes\) FROM wal_segment [^"]+)"', task_source)
delete = one(r'transaction\.execute\("(DELETE FROM db_io_stage [^"]+)"', task_source)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="sqlite-wal-", dir=generated) as area:
    database = Path(area) / "fixture.sqlite"
    with closing(sqlite3.connect(database)) as connection:
        connection.execute("PRAGMA journal_mode=WAL")
        connection.execute("PRAGMA synchronous=FULL")
        connection.execute("CREATE TABLE main.db_io_stage (operation INTEGER PRIMARY KEY, bytes BLOB NOT NULL, number INTEGER)")
        connection.execute("INSERT INTO main.db_io_stage VALUES (99, x'dead', NULL)")
        connection.commit()
        connection.executescript(schema)
        connection.execute(create, (case["document"], case["segment"]))
        connection.commit()
        for operation, fragments in enumerate(case["edits"], 1):
            connection.execute(ensure, (operation,))
            for fragment in fragments:
                connection.execute(stage, (operation, bytes.fromhex(fragment)))
            connection.commit()
            connection.execute("BEGIN IMMEDIATE")
            assert connection.execute(sealed, (case["document"], case["segment"])).fetchone() == (0,)
            connection.execute(append, (case["document"], case["segment"], operation))
            actual_length = connection.execute(length, (case["document"], case["segment"])).fetchone()[0]
            connection.execute(delete, (operation,))
            connection.commit()
        assert actual_length == len(bytes.fromhex(case["expectedHex"]))
    command = [shutil.which("repo"), "tools", "exec", "--light", "bun", "--", str(ticket / "sqlite-wal-oracle.ts"), str(database), case["document"]]
    result = json.loads(subprocess.run(command, cwd=root, check=True, text=True, encoding="utf-8", capture_output=True).stdout)
    expected = {"kind":"blob", "bytes":case["expectedHex"].upper(), "length":actual_length, "sealed":0}
    assert result == {"row":expected, "integrity":{"integrity_check":"ok"}}, result
    print(f"production WAL SQL reopened: {actual_length} bytes, 2 appends, blob type and independent Bun SQLite integrity passed")
    with closing(sqlite3.connect(database)) as connection:
        connection.executescript(schema)
        connection.execute(create, (case["document"], 1))
        connection.execute(ensure, (99,))
        connection.execute(stage, (99, bytes.fromhex("dead")))
        connection.commit()
    with closing(sqlite3.connect(database)) as connection:
        connection.executescript(schema)
        connection.execute(ensure, (99,))
        connection.execute(stage, (99, bytes.fromhex("beef")))
        connection.commit()
        connection.execute("BEGIN IMMEDIATE")
        assert connection.execute(sealed, (case["document"], 1)).fetchone() == (0,)
        connection.execute(append, (case["document"], 1, 99))
        connection.execute(delete, (99,))
        connection.commit()
    stale = json.loads(subprocess.run([*command, "1"], cwd=root, check=True, text=True, encoding="utf-8", capture_output=True).stdout)
    assert stale["row"]["bytes"] == "BEEF", stale
    with closing(sqlite3.connect(database)) as connection:
        assert connection.execute("SELECT hex(bytes) FROM main.db_io_stage WHERE operation = 99").fetchone() == ("DEAD",)
    print("reopened connection discarded interrupted staging and ignored main-table residue")
    with closing(sqlite3.connect(database)) as first, closing(sqlite3.connect(database)) as second:
        first.executescript(schema)
        second.executescript(schema)
        first.execute(ensure, (5,))
        first.execute(stage, (5, bytes.fromhex("aa")))
        first.commit()
        second.execute(ensure, (5,))
        second.execute(stage, (5, bytes.fromhex("bb")))
        second.commit()
        assert first.execute("SELECT hex(bytes) FROM db_io_stage WHERE operation = 5").fetchone() == ("AA",)
        assert second.execute("SELECT hex(bytes) FROM db_io_stage WHERE operation = 5").fetchone() == ("BB",)
    print("same operation ID remained isolated between live connections")
