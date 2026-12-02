"""🧪 Exercise pre-Undo and post-Redo archive comparison against fflate controls."""

from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
oracle = ticket / "xlsx-strict-oracle.py"
reference = ticket / "xlsx-redo-package-reference.mjs"

for profile in ("strict", "transitional"):
    source = generated / f"schema-{profile}-shared-formula.xlsx"
    cleared = generated / f"schema-{profile}-shared-formula-cleared-witness.xlsx"
    with tempfile.TemporaryDirectory(prefix=f"redo-{profile}-", dir=generated) as output:
        subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(reference), str(cleared), output], check=True)
        for name, refusal in (("repacked", None), ("changed", "redo changed workbook part xl/workbook.xml"), ("extra", "redo changed the workbook part inventory")):
            baseline = Path(output) / f"{name}.xlsx"
            command = [sys.executable, "-B", str(oracle), "--profile", profile, "--clear-shared-formula-master", "--cleared-before-undo", str(baseline), str(source), str(cleared)]
            result = subprocess.run(command, capture_output=True, text=True)
            if refusal is None:
                assert result.returncode == 0 and "redo parts match the original clear" in result.stdout, result.stderr
            else:
                assert result.returncode != 0 and refusal in result.stderr, result.stderr
            print(profile, name, "PASS")
