"""🛰️ Submit a public remote-only test on the configured fleet through one exact frozen release."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time
from release_subject import identify

ticket = Path(__file__).resolve().parent
routes = ticket / "🗑️generated/routes"
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
source = sys.argv[1]
log = routes / f"fleet-release-{source[:12]}-macos-qualification.log"
deadline = time.monotonic() + 3600
while time.monotonic() < deadline:
    if log.is_file():
        with log.open() as stream:
            first = stream.readline()
        if first.endswith("\n"):
            binary = Path(first.strip())
            receipt = identify(binary)
            if receipt["sourceDigest"] != source:
                raise ValueError("Frozen release source changed")
            break
    time.sleep(3)
else:
    raise TimeoutError("Release did not publish")
test = next(root.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/⏱*profile/🧪*tests/🟦*.ts")).relative_to(root)
command = [binary, "--lang=en", "fleet", "run", "--on=any", "test-file", "--", test]
print(json.dumps({"subject": receipt, "test": str(test), "content": hashlib.sha256((root/test).read_bytes()).hexdigest()}, ensure_ascii=False), flush=True)
sys.exit(subprocess.call(command, cwd=root))
