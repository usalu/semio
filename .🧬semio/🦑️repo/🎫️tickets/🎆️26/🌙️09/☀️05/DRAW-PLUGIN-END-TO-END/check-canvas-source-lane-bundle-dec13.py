"""📦 Exercise the exact guarded three-lane transfer under an original native caller."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
archive = generated / "wgpu-canvas-source-lane-bundle-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest() == "9be241d3078d279366eaf797ca9c4912d16056417f5938a46eb9d960762dec3d"
with ZipFile(archive) as stage:
    path, = (p for p in stage.namelist() if p.endswith("📥️source-acquire/🦀️.rs"))
    staged = stage.read(path).decode()
runner = ticket / "check-canvas-mounted-source-acquire-dec13.py"
body = runner.read_text()
anchor = "(ticket/'canvas-mounted-source-acquire-dec13.rs').read_text()"
assert body.count(anchor) == 1
body = body.replace(anchor, "staged")
anchor = "(ticket/'check-canvas-mounted-source-acquire-dec13.rs').read_text()"
assert body.count(anchor) == 1
body = body.replace(anchor, anchor + "+(ticket/'check-canvas-source-lane-bundle-dec13.rs').read_text()")
anchor = "binary=out/('mounted-sources.exe' if sys.platform=='win32' else 'mounted-sources');rsp=out/'mounted-sources.rsp'"
assert body.count(anchor) == 1
with TemporaryDirectory(prefix="cb-", dir=generated) as scratch:
    scratch = Path(scratch)
    body = body.replace(anchor, "binary=scratch/'tests';rsp=scratch/'tests.rsp'")
    exec(compile(body, str(runner), "exec"), {"__file__": str(runner), "staged": staged, "scratch": scratch})
