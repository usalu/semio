from pathlib import Path
import json
import subprocess
import sys
import tempfile

ticket, report, rustc = map(Path, sys.argv[1:])
harness = (ticket / "iso16757-type5-report-harness.rs").read_text().replace("PATH_TO_REPORT", json.dumps(str(report.resolve()), ensure_ascii=False))
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as work:
    source = Path(work) / "report.rs"
    binary = Path(work) / "report"
    source.write_text(harness)
    subprocess.run([rustc, "--edition", "2024", "-o", binary, source], check=True)
    subprocess.run([binary], check=True)
