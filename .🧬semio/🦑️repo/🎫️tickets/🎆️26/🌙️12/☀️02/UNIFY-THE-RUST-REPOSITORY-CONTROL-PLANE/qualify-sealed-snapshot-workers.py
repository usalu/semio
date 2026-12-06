"""🪞 Run sealed public copy/digest/selection suites and held-input cancellation against the authenticated release."""
from pathlib import Path
import json
import os
import subprocess
import sys
import time
from release_subject import identify

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
cut = sys.argv[1]
source = Path.cwd() / ".cache/s" / cut
snapshot = source / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot"
record = routes / f"fleet-release-{cut}-macos-qualification.log"
deadline = time.monotonic() + 1800
while time.monotonic() < deadline:
    if record.is_file():
        with record.open() as stream:
            first = stream.readline()
        if first.endswith("\n"):
            break
    time.sleep(2)
else:
    raise TimeoutError(record)
binary = Path(first.strip())
subject = identify(binary)
assert subject["sourceDigest"] == json.loads((source / ".snapshot.json").read_bytes())["digest"]
env = dict(os.environ, SEMIO_TEST_SNAPSHOT_WORKER=str(binary), SEMIO_TOOL_SOURCE_SNAPSHOT=str(binary), SEMIO_TEST_ARTIFACT_DIR=str(generated))
driver = routes / f"{cut}-snapshot-workers.test.ts"
suites = ["📋️inventory", "🧮️digest", "📜️manifest", "🧊️frozen/🗂️selection"]
driver.write_text("".join("import "+json.dumps(str(snapshot / suite / "🧪️tests/🟦️.ts"),ensure_ascii=False)+";\n" for suite in suites))
log = routes / f"{cut}-snapshot-positive.log"
with log.open("wb") as stream:
    subprocess.run(["repo","--lang=en","tools","exec","--light","bun","--","test","--cwd",str(routes),"./"+driver.name],env=env,stdout=stream,stderr=subprocess.STDOUT,check=True)
assert "19 pass" in log.read_text() and " skip" not in log.read_text()
held = routes / f"{cut}-snapshot-input-cancellation.log"
with held.open("wb") as stream:
    subprocess.run([sys.executable, snapshot / "📋️inventory/🧪️tests/interrupted-input.py", binary],env=env,stdout=stream,stderr=subprocess.STDOUT,check=True)
assert len(held.read_text().splitlines()) == 8
assert identify(binary)==subject
print(subject)
