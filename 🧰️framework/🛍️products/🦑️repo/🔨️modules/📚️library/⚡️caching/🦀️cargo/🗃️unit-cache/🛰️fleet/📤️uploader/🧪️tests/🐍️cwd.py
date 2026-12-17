import json
import os
import subprocess
import sys
from pathlib import Path

vector = json.loads(Path(__file__).with_name("uploader-cwd.json").read_text())
cwd = os.path.splitdrive(os.path.abspath(sys.executable))[0] + os.sep
cache = os.path.join(cwd, vector["cachePath"])
assert vector["cwdKind"] == "executable-filesystem-root"
assert os.path.commonpath((cwd, cache)) == cwd and os.path.normcase(cache) != os.path.normcase(cwd)
actual = subprocess.check_output([sys.executable, "-c", "import os; print(os.getcwd())"], cwd=cwd, text=True).strip()
assert os.path.normcase(os.path.realpath(actual)) == os.path.normcase(os.path.realpath(cwd))
print("cwd oracle passed")
