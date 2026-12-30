from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).resolve().parents[1]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
expected = {
    ".nojekyll": b"",
    "CNAME": b"nest.semio-tech.com\n",
    "index.html": b"<title>Nest</title>",
    "404.html": b"<title>Page not found</title>",
    "2d/index.html": b"<title>Nest 2D</title>",
    "3d/index.html": b"<title>Nest 3D</title>",
    "🔌️plugin-modules/🪺️nest/🧾️receipt.json": b'{"fixture":true}',
}


def write(root, files):
    for name, value in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(value)


def deliver(stage, target):
    return subprocess.run(
        ["sh", str(ticket / "nest-deliver.sh"), str(stage), str(target)],
        check=False, capture_output=True, text=True,
    )


with tempfile.TemporaryDirectory(dir=generated) as scratch:
    stage = Path(scratch) / "stage"
    target = Path(scratch) / "target"
    preserved = {".git/marker": b"repository metadata", "README.md": b"Repository text\n"}
    write(stage, expected)
    write(target, {**preserved, "2d/index.html": b"outdated", "old/asset.js": b"outdated asset"})
    (stage / "3d/index.html").unlink()
    assert deliver(stage, target).returncode == 2, "Incomplete stage unexpectedly reached destination"
    assert (target / "2d/index.html").read_bytes() == b"outdated"
    write(stage, {"3d/index.html": expected["3d/index.html"]})
    result = deliver(stage, target)
    assert result.returncode == 0, (result.stdout, result.stderr)
    actual = {file.relative_to(target).as_posix(): file.read_bytes() for file in target.rglob("*") if file.is_file()}
    assert actual == {**expected, **preserved}
    repeat = deliver(stage, target)
    assert repeat.returncode == 0 and not repeat.stdout, (repeat.stdout, repeat.stderr)
print("Pages delivery rejects incomplete stages, preserves repository files, and installs the verified payload idempotently")
