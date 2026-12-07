"""📋 Audit the locked inventory projection across the three release targets."""
from pathlib import Path
import subprocess
import sys
ticket=Path(__file__).resolve().parent
for platform in ("windows","linux","macos"):
    subprocess.run([sys.executable,ticket/"audit-locked-release-target.py",platform,Path.cwd(),"borrowed_rows_envelope"],check=True)
