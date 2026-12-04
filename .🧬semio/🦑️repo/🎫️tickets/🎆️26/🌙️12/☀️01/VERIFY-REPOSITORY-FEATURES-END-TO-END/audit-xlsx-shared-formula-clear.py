"""📋 Prepare independent XLSX witnesses for clearing a shared formula master."""

from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parent
GENERATED = ROOT / "🗑️generated"
WORKSHEET = "xl/worksheets/sheet1.xml"
MASTER = b'<c r="A1"><f t="shared" ref="A1:B1" si="0">C1+1</f><v>6</v></c>'
DEPENDENT = b'<c r="B1"><f t="shared" si="0"/><v>7</v></c>'
IMPLICIT = b'<c><f t="shared" si="0"/><v>7</v></c>'
EXPANDED = b'<c r="B1"><f>D1+1</f><v>7</v></c>'


def write(source, output, replacements):
    """📦 Copy the original package and replace the named worksheet snippets."""
    with ZipFile(source) as incoming, ZipFile(output, "w") as saved:
        for info in incoming.infolist():
            payload = incoming.read(info)
            if info.filename == WORKSHEET:
                for before, after in replacements:
                    assert payload.count(before) == 1, (source, before)
                    payload = payload.replace(before, after)
            saved.writestr(info, payload)


def verify(profile, source, after):
    """🔎 Validate both packages and check the independent formula comparison."""
    validator = ROOT / "audit-xlsx-ecma-schema.py"
    subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", str(validator), "--profile", profile, str(source), str(after)], check=True)
    subprocess.run([sys.executable, str(ROOT / "xlsx-strict-oracle.py"), "--profile", profile, "--clear-shared-formula-master", str(source), str(after)], check=True)


def main():
    """🧪 Exercise both shared-formula profiles, including a schema-valid orphan."""
    for profile in ("strict", "transitional"):
        baseline = GENERATED / f"schema-{profile}-pool.xlsx"
        source = GENERATED / f"schema-{profile}-shared-formula.xlsx"
        cleared = GENERATED / f"schema-{profile}-shared-formula-cleared-witness.xlsx"
        orphaned = GENERATED / f"schema-{profile}-shared-formula-orphan-witness.xlsx"
        write(baseline, source, [
            (b'<c r="A1" t="inlineStr"><is><t>ID</t></is></c>', MASTER),
            (b'<c r="B1" t="inlineStr"><is><t>  Behalten  </t></is></c>', DEPENDENT),
        ])
        write(source, cleared, [(MASTER, b""), (DEPENDENT, EXPANDED)])
        verify(profile, source, cleared)
        implicit = GENERATED / f"schema-{profile}-shared-formula-implicit.xlsx"
        write(source, implicit, [(DEPENDENT, IMPLICIT)])
        verify(profile, implicit, cleared)
        undo = [sys.executable, "-B", str(ROOT / "xlsx-strict-oracle.py"), "--profile", profile, "--restored-shared-formula-master", str(implicit)]
        subprocess.run([*undo, str(implicit)], check=True)
        explicit = subprocess.run([*undo, str(source)], capture_output=True, text=True)
        assert explicit.returncode != 0 and "undo changed the exact shared formula cell at B1" in explicit.stderr, explicit.stderr
        write(source, orphaned, [(MASTER, b"")])
        subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", str(ROOT / "audit-xlsx-ecma-schema.py"), "--profile", profile, str(orphaned)], check=True)
        invalid = subprocess.run(
            [sys.executable, str(ROOT / "xlsx-strict-oracle.py"), "--profile", profile, "--clear-shared-formula-master", str(source), str(orphaned)],
            capture_output=True, text=True, encoding="utf-8", check=False,
        )
        assert invalid.returncode != 0 and "dependent formula did not expand" in invalid.stderr, invalid.stderr
        print(f"{profile}: oracle rejects a surviving cached value with an orphaned formula", flush=True)


if __name__ == "__main__":
    subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", str(Path(__file__).with_name("xlsx_schema_runtime.py")), "--setup"], check=True)
    main()
