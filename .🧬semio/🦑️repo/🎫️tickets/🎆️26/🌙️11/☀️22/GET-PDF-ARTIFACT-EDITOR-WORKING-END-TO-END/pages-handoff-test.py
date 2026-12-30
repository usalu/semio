"""🧪️ Runs the Pages handoff contract against a disposable checkout."""
import hashlib
import json
import runpy
import sqlite3
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).parent
CASE = json.loads((HERE / "pages-handoff-cases.json").read_text(encoding="utf-8"))


def write(root, files):
    for name, value in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(value, encoding="utf-8")


def invoke(source, target, *options):
    return subprocess.run(
        [sys.executable, HERE / "make-site.py", source, target, "pdf.semio-tech.com", *options],
        capture_output=True, text=True, encoding="utf-8",
    )


def check_portable_paths():
    """🪟️ Exercises reserved names and canonical collisions without creating unsafe output."""
    installer = runpy.run_path(str(HERE / "make-site.py"))
    destinations = installer["planned_destinations"]
    cases = CASE["portablePaths"]
    root = Path("/")
    assert set(destinations(root, cases["valid"])) == set(cases["valid"])
    oversized = cases["oversized"]
    for names in [[name] for name in cases["reserved"]] + cases["collisions"] + [[oversized["component"] * oversized["repeat"]]]:
        try:
            destinations(root, names)
        except ValueError:
            pass
        else:
            raise AssertionError(f"unportable paths admitted: {names}")


def check_retention():
    """🛟️ Keeps exactly one earlier release of hashed bundles, judged against an independent SQLite set algebra."""
    cases = CASE["retention"]
    with tempfile.TemporaryDirectory(dir=HERE / "🗑️generated") as temporary, sqlite3.connect(":memory:") as database:
        root = Path(temporary)
        target = root / "target"
        (target / ".git").mkdir(parents=True)
        sources = [root / f"release-{index}" for index in range(len(cases["releases"]))]
        for source, files in zip(sources, cases["releases"]):
            write(source, files)
        database.execute("CREATE TABLE files (release INTEGER, name TEXT)")
        database.executemany("INSERT INTO files VALUES (?, ?)", [(index, name) for index, files in enumerate(cases["releases"]) for name in files])
        current, earlier = None, None
        for step in cases["steps"]:
            release = step["release"]
            if release != current:
                current, earlier = release, current
            oracle = {name for (name,) in database.execute(
                "SELECT name FROM files WHERE release = ? AND name LIKE '🧶️bundles/%' EXCEPT SELECT name FROM files WHERE release = ?",
                (earlier, current))}
            expected = {"🧶️bundles/" + name for name in step["retained"]}
            assert oracle == expected, (step, oracle)
            installed = invoke(sources[release], target)
            assert installed.returncode == 0, installed.stderr
            assert json.loads(installed.stdout)["retained"] == len(expected), installed.stdout
            bundles = target / "🧶️bundles"
            assert sorted(path.relative_to(bundles).as_posix() for path in bundles.rglob("*") if path.is_file()) == sorted(step["bundles"]), step
            manifest = json.loads((target / ".semio-pdf-pages.json").read_text(encoding="utf-8"))
            assert {name for name, value in manifest.items() if value.startswith("retained:")} == expected, manifest
            assert not (target / "plain.js").exists() or release == 0
        kept = target / "🧶️bundles/app-CCCCCCCC.js"
        kept.write_text("local edit", encoding="utf-8")
        refused = invoke(sources[1], target)
        assert refused.returncode != 0 and kept.name in refused.stderr, refused
        kept.unlink()
        dropped = invoke(sources[1], target)
        assert dropped.returncode == 0 and json.loads(dropped.stdout)["retained"] == 0, dropped


def main():
    check_portable_paths()
    check_retention()
    with tempfile.TemporaryDirectory(dir=HERE / "🗑️generated") as temporary:
        root = Path(temporary)
        source, broken, replacement, target = (root / name for name in ("source", "broken", "replacement", "target"))
        (target / ".git").mkdir(parents=True)
        write(target, {**CASE["preserved"], "CNAME": "pdf.semio-tech.com"})
        write(source, {"index.html": CASE["entry"], ".semio-pdf-site": "semio-pdf-site/v1\n", "plugins/🧾️sources.json": "{}", **CASE["assets"]})
        write(broken, {"index.html": CASE["broken"]["entry"]})
        write(replacement, {"index.html": CASE["replacement"]["entry"], **CASE["replacement"]["assets"]})

        refused = invoke(broken, target)
        assert refused.returncode != 0 and CASE["broken"]["path"] in refused.stderr, refused
        assert not (target / "index.html").exists()

        neutral = json.loads((HERE / "static-site-seal-vectors.json").read_text(encoding="utf-8"))
        sealed = root / "sealed"
        seal = root / "site-seal.json"
        write(sealed, dict(neutral["entries"]))
        seal.write_text(json.dumps({
            "schema": "semio.pdf.pages-static-site/v1",
            "captureSha256": "1" * 64, "sha256": neutral["expected"], "site": sealed.name,
            "files": len(neutral["entries"]), "bytes": sum(len(value.encode()) for _, value in neutral["entries"]),
        }), encoding="utf-8")
        exact = invoke(sealed, target, "--site-seal", seal, "--dry-run")
        assert exact.returncode == 0, exact.stderr
        write(sealed, {"z.txt": "other"})
        invalid = invoke(sealed, target, "--site-seal", seal)
        assert invalid.returncode != 0 and "inventory" in invalid.stderr, invalid
        assert not (target / "index.html").exists()

        preview = invoke(source, target, "--dry-run")
        assert preview.returncode == 0, preview.stderr
        assert not (target / "index.html").exists()

        installed = invoke(source, target)
        assert installed.returncode == 0, installed.stderr
        assert (target / "404.html").read_bytes() == (target / "index.html").read_bytes()
        domain = CASE["domain"]
        assert (target / "CNAME").read_bytes() == domain["normalized"].encode("ascii")
        manifest_path = target / ".semio-pdf-pages.json"
        assert json.loads(manifest_path.read_text())["CNAME"] == hashlib.sha256(domain["normalized"].encode("ascii")).hexdigest()

        write(target, {"CNAME": domain["different"]})
        changed_domain = invoke(source, target)
        assert changed_domain.returncode != 0 and "CNAME" in changed_domain.stderr, changed_domain
        assert (target / "CNAME").read_bytes() == domain["different"].encode("ascii")

        write(target, {"CNAME": domain["original"]})
        adopted = invoke(source, target)
        assert adopted.returncode == 0 and json.loads(adopted.stdout)["updated"] == 0, adopted
        assert (target / "CNAME").read_bytes() == domain["original"].encode("ascii")

        windows_domain = domain["normalized"].encode("ascii") + b"\r\n"
        (target / "CNAME").write_bytes(windows_domain)
        windows = invoke(source, target)
        assert windows.returncode == 0 and json.loads(windows.stdout)["updated"] == 0, windows
        assert (target / "CNAME").read_bytes() == windows_domain
        assert json.loads(manifest_path.read_text())["CNAME"] == hashlib.sha256(windows_domain).hexdigest()

        write(target, {"CNAME": domain["normalized"]})
        restored = invoke(source, target)
        assert restored.returncode == 0 and json.loads(restored.stdout)["updated"] == 0, restored
        assert (target / "CNAME").read_bytes() == domain["normalized"].encode("ascii")
        assert json.loads(manifest_path.read_text())["CNAME"] == hashlib.sha256(domain["normalized"].encode("ascii")).hexdigest()
        assert (target / ".nojekyll").is_file()
        assert not (target / ".semio-pdf-site").exists()
        assert not (target / "plugins/🧾️sources.json").exists()
        assert (target / "bundle entry.js").is_file()

        write(target, {"next.js": "local change"})
        collision = invoke(replacement, target)
        assert collision.returncode != 0 and "next.js" in collision.stderr, collision
        assert (target / "index.html").read_text(encoding="utf-8") == CASE["entry"]
        (target / "next.js").unlink()

        write(target, {"bundle entry.js": "local change to a previously installed asset"})
        edited = invoke(replacement, target)
        assert edited.returncode != 0 and "bundle entry.js" in edited.stderr, edited
        write(target, CASE["assets"])

        write(target, CASE["replacement"]["assets"])
        updated = invoke(replacement, target)
        assert updated.returncode == 0, updated.stderr
        assert not (target / "bundle entry.js").exists()
        assert (target / "next.js").is_file()
        assert json.loads(updated.stdout)["updated"] == 2
        repeated = invoke(replacement, target)
        assert repeated.returncode == 0 and json.loads(repeated.stdout)["updated"] == 0
        for name, data in CASE["preserved"].items():
            assert (target / name).read_text(encoding="utf-8") == data, name


if __name__ == "__main__":
    main()
