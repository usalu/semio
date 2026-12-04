from hashlib import sha256
from pathlib import Path
from contextlib import closing
import json
import shutil
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
repo = shutil.which("repo")
if repo is None:
    raise RuntimeError("repo executable required")

with tempfile.TemporaryDirectory(prefix="hub-archive-", dir=generated, ignore_cleanup_errors=True) as temporary:
    base = Path(temporary)
    original, destination = base / "original", base / "restored"
    source, restored, archive = original / "data", destination / "data", original / "backup.tar"
    source.mkdir(parents=True)
    restored.mkdir(parents=True)
    (source / "directory").mkdir()
    (source / "directory" / "state.json").write_text(json.dumps({"name": "München", "version": 1}, ensure_ascii=False), encoding="utf-8")
    (source / "directory" / "🧬.txt").write_text("unicode name", encoding="utf-8")
    database = source / "events.sqlite"
    with closing(sqlite3.connect(database)) as connection, connection:
        connection.execute("create table events(sequence integer primary key, payload text not null)")
        connection.executemany("insert into events values(?, ?)", [(1, "created"), (2, "edited")])
    (source / "empty").write_bytes(b"")
    if max(len(str(path)) for path in source.rglob("*")) > 256:
        raise RuntimeError("fixture path exceeds workspace limit")
    def run(cwd, *arguments):
        subprocess.run([repo, "tools", "exec", "--light", "tar", "--", *map(str, arguments)], check=True, cwd=cwd)
    def digests(root):
        return {str(path.relative_to(root)): sha256(path.read_bytes()).hexdigest() for path in root.rglob("*") if path.is_file()}
    before = digests(source)
    run(original, "-cf", "backup.tar", "-C", "data", ".")
    run(destination, "-xf", "../original/backup.tar", "-C", "data")
    after = digests(restored)
    if before != after:
        raise AssertionError("restored file inventory or digest differs")
    with closing(sqlite3.connect(restored / "events.sqlite")) as connection, connection:
        if connection.execute("pragma integrity_check").fetchone() != ("ok",):
            raise AssertionError("restored SQLite integrity failed")
        if connection.execute("select sequence, payload from events order by sequence").fetchall() != [(1, "created"), (2, "edited")]:
            raise AssertionError("restored SQLite events differ")
        connection.execute("insert into events values(3, 'continued')")
    print(f"archive slice passed: {len(before)} byte-identical files; SQLite integrity, events and next write passed")
