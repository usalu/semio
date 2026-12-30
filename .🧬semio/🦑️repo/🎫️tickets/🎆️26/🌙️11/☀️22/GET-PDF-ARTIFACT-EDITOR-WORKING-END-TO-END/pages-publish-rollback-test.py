"""🛟️ Check recoverability when a Pages publication fails partway through."""
import json
import os
import runpy
import sqlite3
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

HERE = Path(__file__).parent
OUTPUT = HERE / "🗑️generated"
CASES = json.loads((HERE / "pages-publish-rollback.json").read_text(encoding="utf-8"))
INSTALLER = runpy.run_path(str(HERE / "make-site.py"))
MANIFEST = ".semio-pdf-pages.json"
BEFORE = {"index.html": '<script src="first.js"></script>', "first.js": "old first", "replace.js": "old second", "old-a.js": "obsolete a", "old-z.js": "obsolete z"}
AFTER = {"index.html": '<script src="replace.js"></script>', "first.js": "new first", "nested/new.js": "new nested", "replace.js": "new second"}

def write(root, files):
    for name, value in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(value, encoding="utf-8")

def inventory(root):
    return {path.relative_to(root).as_posix(): path.read_bytes() for path in root.rglob("*")
            if path.is_file() and ".git" not in path.relative_to(root).parts}

def install(source, target):
    artifacts, inline, _, wanted, changed, obsolete, *baseline = INSTALLER["plan"](source, target, "pdf.semio-tech.com")
    INSTALLER["install"](target, artifacts, inline, wanted, changed, obsolete, *baseline)

def exercise(case, root):
    name, previous, operation, failed_name, edit, *flags = case
    old_descriptor = bool(flags)
    staging = root / "🗑️generated"
    staging.mkdir()
    with patch.dict(INSTALLER["install"].__globals__, {"__file__": str(root / "make-site.py")}):
        before, after, target = (root / part for part in ("old", "new", "checkout"))
        (target / ".git").mkdir(parents=True)
        write(before, BEFORE)
        write(after, AFTER)
        write(target, {"README.md": "unowned"})
        if previous:
            install(before, target)
        original = inventory(target)
        observed = []
        previous_file = (target / edit).open("r+b") if old_descriptor else None
        replace, unlink = os.replace, Path.unlink

        def fail_once(path, mode):
            if path == target / failed_name and operation == mode and not observed:
                observed.append(path)
                if previous_file is not None:
                    previous_file.write(b"concurrent local bytes")
                    previous_file.flush()
                elif edit:
                    (target / edit).write_bytes(b"concurrent local bytes")
                raise OSError("injected publication failure")

        def replace_stub(source, destination):
            fail_once(destination, "replace")
            return replace(source, destination)

        def unlink_stub(path, *args, **kwargs):
            fail_once(path, "unlink")
            return unlink(path, *args, **kwargs)

        try:
            with patch.object(os, "replace", replace_stub), patch.object(Path, "unlink", unlink_stub):
                install(after, target)
        except OSError as error:
            assert "injected publication failure" in str(error), error
            if edit:
                assert "recovery" in str(error).lower() and edit in str(error), error
        else:
            raise AssertionError("publication did not report the injected error")
        finally:
            if previous_file is not None:
                previous_file.close()
            retained = set(staging.glob("pages-*"))
            if edit and retained:
                assert len(retained) == 1
                backup = list((next(iter(retained)) / "original").iterdir())
                expected_backup = b"concurrent local bytes" if old_descriptor else b"old first"
                assert expected_backup in {path.read_bytes() for path in backup}, backup
                import shutil
                shutil.rmtree(next(iter(retained)))
            else:
                assert not retained, retained

        assert observed == [target / failed_name]
        with sqlite3.connect(":memory:") as db:
            db.execute("CREATE TABLE state (path TEXT PRIMARY KEY, content BLOB)")
            db.executemany("INSERT INTO state VALUES (?, ?)", original.items())
            if edit:
                remaining = b"new first" if old_descriptor else b"concurrent local bytes"
                assert db.execute("UPDATE state SET content=? WHERE path=?", (remaining, edit)).rowcount == 1
            expected = dict(db.execute("SELECT path, content FROM state"))
        assert inventory(target) == expected, name
        assert not (target / "nested").exists()
        if not edit:
            install(after, target)
            current = inventory(target)
            receipt = json.loads(current.pop(MANIFEST))
            assert set(receipt) == set(current) - {"README.md"}
            assert all(current[key] == value.encode() for key, value in AFTER.items())
            assert not ({"old-a.js", "old-z.js"} & set(current))

def main():
    failures = []
    for case in CASES:
        try:
            with TemporaryDirectory(dir=OUTPUT) as temporary:
                exercise(case, Path(temporary))
        except AssertionError as error:
            failures.append(f"{case[0]}: {error}")
    assert not failures, failures
    print(f"{len(CASES)} exact installer failure cases passed with independent SQLite inventory")

if __name__ == "__main__":
    main()
