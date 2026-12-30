"""🪢️ Verify that a Pages plan grants authority over its original checkout state."""
import json
import runpy
import sqlite3
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).parent
CASES = json.loads((HERE / "pages-publish-guard.json").read_text(encoding="utf-8"))
INSTALLER = runpy.run_path(str(HERE / "make-site.py"))
HOST = "pdf.semio-tech.com"
INITIAL = {"index.html": '<script src="replace.js"></script>', "keep.css": "retained", "replace.js": "old", "obsolete.js": "obsolete"}
UPDATED = {"index.html": INITIAL["index.html"], "keep.css": "retained", "replace.js": "new"}


def write(root, files):
    root.mkdir(exist_ok=True)
    for name, value in files.items():
        (root / name).write_text(value, encoding="utf-8")


def inventory(root):
    return {path.name: path.read_bytes() for path in root.iterdir() if path.is_file()}


def install(source, target):
    artifacts, inline, _, wanted, changed, obsolete, *baseline = INSTALLER["plan"](source, target, HOST)
    return lambda: INSTALLER["install"](target, artifacts, inline, wanted, changed, obsolete, *baseline)


def exercise(path, scope, edit, refused):
    with TemporaryDirectory(dir=HERE / "🗑️generated") as temporary:
        root = Path(temporary)
        before, after, target = (root / name for name in ("before", "after", "checkout"))
        (target / ".git").mkdir(parents=True)
        write(before, INITIAL)
        write(after, UPDATED)
        write(target, {"README.md": "unowned"})
        if scope != "new-receipt":
            install(before, target)()
        publish = install(after, target)
        if scope == "new-receipt":
            (target / path).mkdir()
        elif edit is None:
            (target / path).unlink()
        else:
            write(target, {path: edit})
        original = inventory(target)
        try:
            publish()
        except ValueError as error:
            expected_path = "manifest" if scope in {"receipt", "new-receipt"} else path
            assert refused and expected_path in str(error), error
            assert inventory(target) == original, "refusal changed the checkout"
            if scope == "new-receipt":
                assert (target / path).is_dir()
            return
        assert not refused, "conflicting publication admitted"
        expected = {**UPDATED, "README.md": "unowned", "404.html": UPDATED["index.html"], "CNAME": HOST + "\n", ".nojekyll": ""}
        if scope == "unowned":
            expected[path] = edit
        result = inventory(target)
        manifest = json.loads(result.pop(".semio-pdf-pages.json"))
        assert set(manifest) == set(expected) - {"README.md"}
        assert result == {name: value.encode() for name, value in expected.items()}, result


def main():
    failures = []
    with sqlite3.connect(":memory:") as database:
        for name, path, scope, edit, refused in CASES:
            prior = {"CNAME": HOST + "\n", "keep.css": "retained", "replace.js": "old", "obsolete.js": "obsolete", ".semio-pdf-pages.json": "original receipt", "README.md": "unowned"}[path]
            if scope == "new-receipt":
                prior = None
            witness = database.execute("SELECT ? <> 'unowned' AND ? IS NOT ?", (scope, prior, edit)).fetchone()[0]
            assert bool(witness) == refused, (name, witness)
            try:
                exercise(path, scope, edit, refused)
            except (AssertionError, OSError) as error:
                failures.append(f"{name}: {error}")
    assert not failures, failures
    print(f"{len(CASES)} prepublication cases passed with independent SQLite decisions")


if __name__ == "__main__":
    main()
