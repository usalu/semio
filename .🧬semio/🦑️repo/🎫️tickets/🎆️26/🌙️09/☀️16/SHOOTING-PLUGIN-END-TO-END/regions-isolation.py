"""🗺️ Runs the region tests of the projected linework crate, without cargo; further arguments go to the test binary."""
from pathlib import Path
import subprocess
import sys

harness = Path(__file__).resolve().parent / "linework-isolation.py"
sys.exit(subprocess.run([sys.executable, harness, "regions::", *sys.argv[1:]]).returncode)
