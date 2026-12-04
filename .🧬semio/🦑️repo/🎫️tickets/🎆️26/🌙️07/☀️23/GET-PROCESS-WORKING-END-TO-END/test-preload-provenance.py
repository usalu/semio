"""🧪 Compare provenance against zsh substitution and Node OpenSSL hashing."""
import importlib.util
import subprocess
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("preload", root / "browser_preload_provenance.py")
preload = importlib.util.module_from_spec(spec)
spec.loader.exec_module(preload)
shell = next(line for line in (root / "run-forest-render.sh").read_text().splitlines() if line.startswith("if [ -n \"$PRELOAD_FILE\" ]"))
node = r"""
const {execFileSync} = require("node:child_process");
const {createHash} = require("node:crypto");
const [root, file, line] = process.argv.slice(1);
const bytes = execFileSync("zsh", ["-c", line + "\nprintf '%s' \"$PRELOAD\""], {env: {...process.env, T: root, PRELOAD_FILE: file}});
process.stdout.write(createHash("sha256").update(bytes).digest("hex"));
"""
def oracle(directory, source):
    return subprocess.check_output(["repo", "tools", "exec", "--light", "node", "--", "-e", node, str(directory), source, shell], text=True, env=__import__("os").environ | {"SEMIO_LANGUAGE": "en"}).strip()

for scenario, source in [("process-actions-world.json", "actions-preload.js"), ("process-interactions.json", "actions-preload.js"), ("process-actions-wu.json", "wu-preload.js"), ("process-load-trace.json", ""), ("process-role-cycle.json", "")]:
    assert preload.digest(scenario) == oracle(root, source)
with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as folder:
    directory = Path(folder)
    preload.ROOT = directory
    for data in (b"payload", b"payload\n", b"payload\n\n", b"payload\r\n\n"):
        (directory / "actions-preload.js").write_bytes(data)
        assert preload.digest("process-actions-world.json") == oracle(directory, "actions-preload.js")
print("zsh command substitution and Node OpenSSL hashes agree for all preload sources and trailing-newline fixtures")
