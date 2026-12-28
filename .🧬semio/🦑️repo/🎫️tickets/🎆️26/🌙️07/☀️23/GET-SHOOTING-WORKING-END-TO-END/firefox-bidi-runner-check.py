from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import patch
from urllib.request import urlopen
import runpy
import sys

ticket = Path(__file__).resolve().parent
runner = runpy.run_path(str(ticket / "run-firefox-bidi.py"))
import_runner = runpy.run_path(str(ticket / "run-firefox-bidi-import.py"))
calls = []
def check(command, *, cwd, env, timeout):
    assert command[:6] == ["repo", "tools", "exec", "--light", "bun", "--"]
    script, url, *options = command[6:]
    assert Path(script).name == "firefox-bidi-smoke.ts"
    assert timeout == 360
    with urlopen(url, timeout=5) as response:
        assert response.read() == b"fixture"
    if options:
        assert len(options) == 1 and Path(options[0]).name == "◀️hexagonal-cut-concrete-forest-left.glb"
        assert Path(options[0]).stat().st_size == 86112
    calls.append(options)
    return SimpleNamespace(returncode=0)

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="firefox-runner-", dir=generated) as scratch:
    site = Path(scratch)
    (site / "index.html").write_bytes(b"fixture")
    with patch.object(sys, "argv", ["runner", str(site)]), patch("subprocess.run", side_effect=check):
        assert runner["main"]() == 0
        assert import_runner["main"]() == 0
assert len(calls) == 2 and not calls[0] and calls[1]
print("Verified stock Firefox startup and optional import commands and loopback delivery; browser launches were mocked.")
