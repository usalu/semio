"""✅ Exercise the shared-formula undo oracle with exact and altered workbook controls."""

import ast
from pathlib import Path
import subprocess
import sys
import tempfile
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
oracle = ticket / "xlsx-strict-oracle.py"
for source in (ticket / "xlsx-replay.py", oracle):
    ast.parse(source.read_text())

with tempfile.TemporaryDirectory(prefix="undo-oracle-", dir=generated) as temporary:
    directory = Path(temporary)
    for profile in ("strict", "transitional"):
        fixture = generated / f"schema-{profile}-shared-formula.xlsx"
        args = [sys.executable, "-B", str(oracle), "--profile", profile, "--restored-shared-formula-master", str(fixture)]
        positive = subprocess.run([*args, str(fixture)], capture_output=True, text=True, check=True)
        assert "undo restored both exact shared formula cells" in positive.stdout
        control = directory / f"{profile}-wrong-shared-group.xlsx"
        with ZipFile(fixture) as left, ZipFile(control, "w") as right:
            for info in left.infolist():
                value = left.read(info)
                if info.filename == "xl/worksheets/sheet1.xml":
                    assert value.count(b'si="0"') == 2
                    value = value.replace(b'si="0"', b'si="3"')
                right.writestr(info, value)
        negative = subprocess.run([*args, str(control)], capture_output=True, text=True)
        assert negative.returncode != 0
        assert "undo changed the exact shared formula cell at A1" in negative.stderr, negative.stderr
        print(f"PASS {profile}: exact shared-formula undo accepted, changed shared index rejected")
