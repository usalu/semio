import hashlib
import json
import os
import runpy
import tempfile
from pathlib import Path

module = runpy.run_path(str(Path(__file__).with_name("draw-pages-promotion-check-dec28.py")))
inspect, inventory = module["inspect"], module["inventory"]

def row(path, data):
    return {"path": path, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}

def refuses(action):
    try:
        action()
    except (ValueError, AssertionError):
        return
    raise AssertionError("Expected refusal")

with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated") as folder:
    root = Path(folder)
    candidate, destination = root / "candidate", root / "destination"
    candidate.mkdir()
    destination.mkdir()
    (destination / ".git").mkdir()
    (destination / ".git" / "ignored").write_bytes(b"0123456789")
    (destination / "CNAME").write_bytes(b"domain")
    (destination / "README.md").write_bytes(b"readme")
    (destination / ".semio-export.json").write_text(json.dumps({"current": ["index.html"]}))
    data = b"new"
    (candidate / "index.html").write_bytes(data)
    candidate_receipt = {"version": 1, "files": [row("index.html", data)]}
    (candidate / ".semio-site.json").write_text(json.dumps(candidate_receipt))
    (destination / "index.html").write_bytes(data)
    (destination / "extra").write_bytes(b"extra")
    plan = inspect(candidate, destination, False)
    assert plan["unchanged"] == 1 and plan["projectedTreeEstimate"]["files"] == 6
    (destination / ".semio-site.json").write_text(json.dumps({"version": 1, "files": []}))
    report = inspect(candidate, destination, False)
    assert report["candidatePathsNotOwned"] == ["index.html"]
    assert "extra" in report["unownedPaths"] and "index.html" in report["unownedPaths"]
    refuses(lambda: inspect(candidate, destination, True))
    (destination / ".semio-site.json").write_text(json.dumps(candidate_receipt))
    verified = inspect(candidate, destination, True)
    assert verified["candidatePathsNotOwned"] == []
    assert "extra" in verified["unownedPaths"] and verified["siteTree"]["files"] == 6
    (destination / "index.html").write_bytes(b"bad")
    refuses(lambda: inspect(candidate, destination, True))
    (destination / "index.html").write_bytes(data)
    refuses(lambda: inventory(destination, max_file=4))
    actual = inventory(destination)["bytes"]
    assert inventory(destination, max_total=actual)["bytes"] == actual
    refuses(lambda: inventory(destination, max_total=actual - 1))
    (destination / "link").symlink_to("extra")
    refuses(lambda: inventory(destination))
    (destination / "link").unlink()
    os.link(destination / "extra", destination / "hard")
    refuses(lambda: inventory(destination))
    (destination / "hard").unlink()
    for number in range(10):
        with (destination / f"sparse-{number}").open("wb") as stream:
            stream.truncate(100_000_000)
    refuses(lambda: inspect(candidate, destination, False))
    for number in range(10):
        (destination / f"sparse-{number}").unlink()
    (candidate / "index.html").write_bytes(b"bad")
    refuses(lambda: inspect(candidate, destination, False))
print("Pages tree preflight: projection, receipt custody, mutation, size boundaries, symlink and hardlink checks passed.")
