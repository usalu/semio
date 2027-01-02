from pathlib import Path
import importlib.util
import os
import subprocess
import sys
import tempfile
from unittest.mock import patch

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
    "2d/🔌️plugin-modules/🪺️nest/🧾️receipt.json": b'{"fixture":"2d"}',
    "3d/🔌️plugin-modules/🪺️nest/🧾️receipt.json": b'{"fixture":"3d"}',
}


def write(root, files):
    for name, value in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(value)


def deliver(stage, target, oracle=False):
    return subprocess.run(
        (["sh", str(ticket / "nest-deliver.sh")] if oracle else [sys.executable, str(ticket / "nest-release/deliver.py")]) + [str(stage), str(target)],
        check=False, capture_output=True, text=True,
    )


with tempfile.TemporaryDirectory(dir=generated) as scratch:
    stage = Path(scratch) / "stage"
    target = Path(scratch) / "target"
    oracle = Path(scratch) / "oracle"
    preserved = {".git/marker": b"repository metadata", "README.md": b"Repository text\n"}
    write(stage, expected)
    write(target, {**preserved, "2d/index.html": b"outdated", "old/asset.js": b"outdated asset"})
    write(oracle, {**preserved, "2d/index.html": b"outdated", "old/asset.js": b"outdated asset"})
    (stage / "3d/index.html").unlink()
    assert deliver(stage, target).returncode == 2, "Incomplete stage unexpectedly reached destination"
    assert (target / "2d/index.html").read_bytes() == b"outdated"
    write(stage, {"3d/index.html": expected["3d/index.html"]})
    try:
        (stage / "unsafe").symlink_to(stage / "index.html")
    except (OSError, NotImplementedError):
        pass
    else:
        assert deliver(stage, target).returncode == 2
        assert (target / "2d/index.html").read_bytes() == b"outdated"
        (stage / "unsafe").unlink()
    spec = importlib.util.spec_from_file_location("delivery", ticket / "nest-release/deliver.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    from hashlib import sha256
    mounted = {name: sha256(value).hexdigest() for name, value in expected.items()}
    baseline = {"2d/index.html": sha256(b"outdated").hexdigest(), "old/asset.js": sha256(b"outdated asset").hexdigest()}
    for path, content, message in (
        (stage / "3d/index.html", b"replaced after mount", "Mounted release bytes differ"),
        (target / "2d/index.html", b"peer change", "Pages checkout bytes differ"),
    ):
        previous = path.read_bytes()
        path.write_bytes(content)
        replace_checked = os.replace
        with patch.object(module.os, "replace", wraps=replace_checked) as rename:
            try:
                module.deliver(stage, target, mounted, baseline)
                raise AssertionError("Refused bytes unexpectedly reached Pages")
            except ValueError as error:
                assert message in str(error)
            rename.assert_not_called()
        assert path.read_bytes() == content
        path.write_bytes(previous)
    replace = os.replace
    installed = 0
    def fail_install(source, destination):
        global installed
        if Path(source).parent.name == "snapshot":
            installed += 1
            if installed == 2:
                raise OSError("injected installation failure")
        return replace(source, destination)
    try:
        with patch.object(module.os, "replace", side_effect=fail_install):
            module.deliver(stage, target)
        raise AssertionError("Injected installation failure was ignored")
    except OSError as error:
        assert "injected installation failure" in str(error)
    assert {file.relative_to(target).as_posix(): file.read_bytes() for file in target.rglob("*") if file.is_file()} == {**preserved, "2d/index.html": b"outdated", "old/asset.js": b"outdated asset"}
    digest = module.digest
    try:
        with patch.object(module, "digest", side_effect=lambda path: b"mismatch" if target in path.parents else digest(path)):
            module.deliver(stage, target)
        raise AssertionError("Injected verification failure was ignored")
    except OSError as error:
        assert "Destination differs" in str(error)
    assert {file.relative_to(target).as_posix(): file.read_bytes() for file in target.rglob("*") if file.is_file()} == {**preserved, "2d/index.html": b"outdated", "old/asset.js": b"outdated asset"}
    module.deliver(stage, target, mounted, baseline)
    actual = {file.relative_to(target).as_posix(): file.read_bytes() for file in target.rglob("*") if file.is_file()}
    assert actual == {**expected, **preserved}
    if sys.platform == "darwin":
        result = deliver(stage, oracle, oracle=True)
        assert result.returncode == 0, (result.stdout, result.stderr)
        assert {file.relative_to(oracle).as_posix(): file.read_bytes() for file in oracle.rglob("*") if file.is_file()} == actual
    repeat = deliver(stage, target)
    assert repeat.returncode == 0 and not repeat.stdout, (repeat.stdout, repeat.stderr)
print("Pages delivery rejects incomplete stages, preserves repository files, and installs the verified payload idempotently")
