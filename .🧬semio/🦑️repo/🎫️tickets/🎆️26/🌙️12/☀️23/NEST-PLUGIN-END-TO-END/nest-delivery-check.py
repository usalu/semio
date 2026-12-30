"""Verify the Pages handoff in an isolated checkout."""
from pathlib import Path
import shutil
import subprocess


ticket = Path(__file__).resolve().parent
scratch = ticket / "🗑️generated" / "delivery-check"
stage = scratch / "staging"
checkout = scratch / "checkout"
receipt = Path("🔌️plugin-modules/🪺️nest/🧾️receipt.json")
payload = {
    Path("index.html"): "Nest home",
    Path("404.html"): "Nest fallback",
    Path("2d/index.html"): "Nest 2D",
    Path("3d/index.html"): "Nest 3D",
    Path(".nojekyll"): "",
    Path("CNAME"): "nest.semio-tech.com\n",
    receipt: '{"pluginId":"nest","profile":"release"}',
}
preserved = {
    Path(".git/config"): "fake Pages checkout",
    Path("README.md"): "original README",
}


def write(root, relative, contents):
    path = root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(contents, encoding="utf-8")


def content_tree(root):
    return {
        path.relative_to(root): path.read_text(encoding="utf-8")
        for path in root.rglob("*")
        if path.is_file()
    }


def deliver(source, destination):
    return subprocess.run(
        ["sh", ticket / "nest-deliver.sh", source, destination],
        capture_output=True,
        text=True,
    )


if scratch.exists():
    raise SystemExit(f"Remove prior verification artifacts at {scratch}")
try:
    initial = preserved | {Path("old.txt"): "obsolete"}
    for path, contents in initial.items():
        write(checkout, path, contents)
    for path, contents in payload.items():
        if path != receipt:
            write(stage, path, contents)
    assert deliver(stage, checkout).returncode != 0
    assert content_tree(checkout) == initial
    write(stage, receipt, payload[receipt])
    assert deliver(stage, stage).returncode != 0
    assert content_tree(stage) == payload
    result = deliver(stage, checkout)
    assert result.returncode == 0, result.stderr + result.stdout
    assert content_tree(checkout) == (preserved | payload)
    result = deliver(stage, checkout)
    assert result.returncode == 0, result.stderr + result.stdout
    assert content_tree(checkout) == (preserved | payload)
    print("Release delivery rejects incomplete and overlapping paths, preserves checkout metadata, and is repeatable.")
finally:
    shutil.rmtree(scratch)
