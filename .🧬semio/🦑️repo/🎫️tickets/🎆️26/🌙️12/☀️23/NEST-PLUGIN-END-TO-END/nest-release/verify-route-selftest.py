import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from verify import verify_browser_builds

here = Path(__file__).resolve().parent
generated = here.parent / "🗑️generated"
generated.mkdir(exist_ok=True)


def write(root, name, value):
    path = root / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(value, encoding="utf-8")


def refused(run):
    try:
        run()
    except ValueError:
        return
    raise AssertionError("Expected refusal")


with TemporaryDirectory(dir=generated) as scratch:
    scratch = Path(scratch)
    stage, two, three, site = (scratch / name for name in ("stage", "two", "three", "site"))
    asset = "assets/entry-a0123456.js"
    html = f'<meta charset="UTF-8" /><title>original</title><script type="module" src="/{asset}"></script>'
    previews = {"icon": "icon.svg", "editors": [{"picture": "2d.svg"}, {"picture": "3d.svg"}]}
    write(site, "site.json", json.dumps(previews))
    for name in ("icon.svg", "2d.svg", "3d.svg"):
        write(site, name, '<svg xmlns="http://www.w3.org/2000/svg"/>')
    for mode, build in (("2d", two), ("3d", three)):
        write(build, "index.html", html)
        write(build, asset, "shared")
        write(build, "🖼️assets/font.woff", "font")
        write(build, "🧶️bundles/shared-b0123456.js", "bundle")
        write(build, "runtime/worker.js", mode)

    def assemble(destination):
        return subprocess.run(
            [sys.executable, here / "assemble.py", two, three, destination, site / "site.json"],
            capture_output=True, text=True, check=False,
        )

    result = assemble(stage)
    assert result.returncode == 0, (result.stdout, result.stderr)

    def verify():
        verify_browser_builds(stage, (("2d", two), ("3d", three)))

    verify()
    write(stage / "2d", "runtime/worker.js", "3d")
    refused(verify)
    write(stage / "2d", "runtime/worker.js", "2d")
    write(stage, asset, "tampered")
    refused(verify)
    write(stage, asset, "shared")
    write(stage / "3d", asset, "tampered")
    refused(verify)
    write(stage / "3d", asset, "shared")
    write(stage / "3d", "index.html", html)
    refused(verify)
    write(three, asset, "conflict")
    assert assemble(scratch / "conflict").returncode == 1

print("Pages assembly preserves distinct route-local workers and rejects incompatible shared assets")
