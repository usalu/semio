from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock
import ast
import json
from subprocess import TimeoutExpired
import tempfile

root = Path(__file__).parent / "🗑️generated"
source = (root / "restart-failed-sourcing.py").read_text()
tree = ast.parse(source)
node = next(n for n in tree.body if isinstance(n, ast.If) and "sourcing-dev-after-contained-retry-2026-12-05-0140" in ast.unparse(n.test))
code = compile(ast.Module(body=[node], type_ignores=[]), "guard", "exec")
with tempfile.TemporaryDirectory(dir=root) as tmp:
    marker = Path(tmp)
    (marker / "presence-live.pid").write_text("80444")
    (marker / "presence-live.exit").write_text("1")
    for name, owner, worker, free, expected in [
        ("sourcing-dev-after-contained-retry-2026-12-05-0140", False, False, 0, 1),
        ("sourcing-dev-other", False, False, 0, 0),
        ("sourcing-dev-after-contained-retry-2026-12-05-0140", True, False, 0, 0),
        ("sourcing-dev-after-contained-retry-2026-12-05-0140", False, True, 0, 0),
        ("sourcing-dev-after-contained-retry-2026-12-05-0140", False, False, 20 * 1024**3, 0),
    ]:
        def kill(pid, signal):
            if not {80444: owner, 88839: worker}[pid]:
                raise ProcessLookupError()
        run = Mock(return_value=SimpleNamespace(returncode=0))
        subprocess = SimpleNamespace(run=run, DEVNULL=None)
        os = SimpleNamespace(kill=kill)
        disk = SimpleNamespace(disk_usage=lambda _: SimpleNamespace(free=free))
        exec(code, dict(new_name=name, root=marker, Path=Path, os=os, shutil=disk, subprocess=subprocess, json=json))
        assert run.call_count == expected
        if expected:
            assert run.call_args.kwargs["timeout"] == 180
    run = Mock(side_effect=TimeoutExpired(["repo"], 180))
    dead = Mock(side_effect=ProcessLookupError)
    low = SimpleNamespace(disk_usage=lambda _: SimpleNamespace(free=0))
    exec(code, dict(new_name="sourcing-dev-after-contained-retry-2026-12-05-0140", root=marker, Path=Path, os=SimpleNamespace(kill=dead), shutil=low, subprocess=SimpleNamespace(run=run, DEVNULL=None, TimeoutExpired=TimeoutExpired), json=json))
    assert run.call_count == 1
    (marker / "presence-live.exit").unlink()
    run = Mock()
    exec(code, dict(new_name="sourcing-dev-after-contained-retry-2026-12-05-0140", root=marker, Path=Path, os=os, shutil=disk, subprocess=SimpleNamespace(run=run, DEVNULL=None), json=json))
    assert not run.called
print("guard cases passed")
