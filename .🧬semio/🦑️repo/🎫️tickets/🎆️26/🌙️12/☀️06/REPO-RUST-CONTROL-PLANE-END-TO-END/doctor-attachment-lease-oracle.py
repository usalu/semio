"""🔒 Check the doctor attachment boundary against SQLite's independent locking backend."""
from hashlib import sha256
from pathlib import Path
import json
import sqlite3
import sys
import tempfile


def result(case, root):
    control = root / ".cache/b/c"
    lease_image = root / ".cache/b/l"
    target = lease_image if case["target"] == "leases" else root / ".cache/b/d"
    target.mkdir(parents=True)
    if case["control"] == "present":
        control.mkdir(parents=True)
    if case["cancelled"]:
        return "cancelled"
    if not control.is_dir():
        return "unavailable"
    namespace = control
    if target != lease_image:
        data = lease_image / "m/data"
        data.mkdir(parents=True)
        if data.stat().st_dev == lease_image.stat().st_dev:
            assert not list(data.iterdir())
            return "unavailable"
        namespace = data

    key = sha256(f"native-fixed-image:{target}".encode()).hexdigest()
    database = namespace / (key + ".sqlite")
    owner = sqlite3.connect(database, timeout=0)
    contender = sqlite3.connect(database, timeout=0)
    try:
        version = owner.execute("PRAGMA journal_mode=delete").fetchone()[0]
        assert version == "delete"
        owner.execute("CREATE TABLE resource (name TEXT NOT NULL)")
        owner.commit()
        holding = owner if case["writer"] else contender
        waiting = contender if case["writer"] else owner
        holding.execute("BEGIN EXCLUSIVE")
        try:
            waiting.execute("BEGIN EXCLUSIVE")
        except sqlite3.OperationalError as error:
            assert error.sqlite_errorcode == sqlite3.SQLITE_BUSY
        else:
            raise AssertionError("SQLite accepted a competing writer")
        holding.rollback()
        waiting.execute("BEGIN EXCLUSIVE")
        waiting.rollback()
        return "busy" if case["writer"] else "held"
    finally:
        contender.close()
        owner.close()


def main():
    fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    parent = Path(__file__).parent / "🗑️generated"
    for case in fixture["cases"]:
        with tempfile.TemporaryDirectory(dir=parent, prefix="doct-") as directory:
            projection = result(case, Path(directory))
            assert projection == case["result"], (case["id"], projection)
    print(f"{len(fixture['cases'])} attachment lease cases agreed with SQLite")


if __name__ == "__main__":
    main()
