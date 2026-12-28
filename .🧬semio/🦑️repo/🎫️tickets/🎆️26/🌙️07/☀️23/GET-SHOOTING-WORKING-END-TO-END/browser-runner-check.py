from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import patch
from urllib.request import urlopen
import runpy
import sys

ticket = Path(__file__).resolve().parent
runner = runpy.run_path(str(ticket / "run-browser-acceptance.py"))
expected = (
    "browser-acceptance.ts",
    "browser-acceptance.ts",
    "import-retry-acceptance.ts",
    "model-formats-acceptance.ts",
    "geometry-acceptance.ts",
    "browser-acceptance.ts",
    "keyboard-acceptance.ts",
    "mobile-acceptance.ts",
    "multi-shot-acceptance.ts",
    "startup-perf.ts",
)
calls = []

def check(command, *, cwd, env, timeout):
    ingress = ["repo", "tools", "exec", "--light", "bun", "--"]
    assert command[:len(ingress)] == ingress
    script, url, *arguments = command[len(ingress):]
    path = Path(script)
    assert path.is_file() and cwd == runner["WORKSPACE"] and timeout == 360
    with urlopen(url, timeout=5) as response:
        assert response.read() == b"browser fixture"
    with urlopen(url.rsplit("/", 1)[0] + "/mesh/probe.glb", timeout=5) as response:
        assert response.read() == b"fixture asset"
    if path.name in ("import-retry-acceptance.ts", "geometry-acceptance.ts", "mobile-acceptance.ts"):
        assert len(arguments) == 1 and Path(arguments[0]).stat().st_size == 86112
    calls.append(path.name)
    return SimpleNamespace(returncode=0)

with TemporaryDirectory(prefix="ba-", dir=ticket / "🗑️generated") as scratch:
    root = Path(scratch)
    site = root / "site"
    site.mkdir()
    entry = "🌐️.html"
    (site / entry).write_text("browser fixture")
    fallback = root / "fallback"
    (fallback / "mesh").mkdir(parents=True)
    (fallback / "mesh" / "probe.glb").write_bytes(b"fixture asset")
    arguments = ["runner", str(site), "--entry", entry, "--asset-fallback", str(fallback)]
    with patch.object(sys, "argv", arguments), patch("subprocess.run", side_effect=check):
        assert runner["main"]() == 0
assert tuple(calls) == expected
print("Verified all ten browser command routes and actual loopback serving with catalog fallback.")
