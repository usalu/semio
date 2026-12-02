"""🔎 Read exact Strict and Transitional cell text with a bundled LibreOffice when available."""

import argparse
import csv
from pathlib import Path
import runpy
import shutil
import subprocess
from tempfile import TemporaryDirectory

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser-output", type=Path, help="Check all four saved browser workbooks in this replay directory")
options = parser.parse_args()
soffice = shutil.which("soffice")
if not soffice:
    raise SystemExit("LibreOffice executable is unavailable")
edited = runpy.run_path(str(ticket / "audit-xlsx-browser-whitespace.py"))["edited"]

with TemporaryDirectory(prefix="lo-xlsx-", dir=generated) as work:
    root = Path(work)
    instance = f"-env:UserInstallation={(root / 'profile').as_uri()}"
    cases = {}
    for profile in ("strict", "transitional"):
        if options.browser_output is not None:
            for name, column in (("escaped-text", 0), ("escaped-shared-text", 4)):
                path = options.browser_output / f"{profile}-{name}-saved.xlsx"
                retry = path.parent / "retry" / path.name
                path = retry if retry.is_file() else path
                if not path.is_file():
                    raise FileNotFoundError(path)
                cases[path] = {column: "  _x000D_  "}
        else:
            pool = generated / f"schema-{profile}-pool.xlsx"
            cases[pool] = {1: "  Behalten  ", 4: "  Pool  "}
            for target, fixture, column in (("A1", "cdata-text", 0), ("E1", "pool", 4)):
                original = generated / f"schema-{profile}-{fixture}.xlsx"
                for control, value in (("exact", "  _x000D_  "), ("trimmed", "_x000D_")):
                    path = root / f"{profile}-{target}-{control}.xlsx"
                    edited(original, path, target, control)
                    cases[path] = {column: value}
    out = root / "csv"
    out.mkdir()
    result = subprocess.run(
        [soffice, instance, "--headless", "--convert-to", "csv:Text - txt - csv (StarCalc):44,34,76,1", "--outdir", str(out), *map(str, cases)],
        capture_output=True, text=True, timeout=60, check=True,
    )
    print(result.stdout.strip())
    for path, expectations in cases.items():
        with (out / path.with_suffix(".csv").name).open(encoding="utf-8-sig", newline="") as contents:
            row = next(csv.reader(contents))
        observed = {column: row[column] for column in expectations}
        assert observed == expectations, (path.name, observed, expectations, result.stderr)
        print(path.name, observed, "PASS")
