"""🐧 Observe retained keyboard history on the qualified ARM64 Linux standalone."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ticket=Path(__file__).resolve().parent
root=Path.cwd()
generated=ticket/"🗑️generated"
routes=generated/"routes"
guest=generated/"linux-guest"
dashboard=json.loads((routes/"706d83b4acab-dashboard-linux-subject.json").read_bytes())
driver=json.loads((routes/"706d-dashboard-linux-driver.json").read_bytes())
assert dashboard["cut"]==driver["sourceDigest"]
binary=Path(dashboard["binary"])
jdriver=Path(driver["driver"])
probe=guest/"probe-dashboard-measured"
runner=ticket/"run-linux-guest.py"
journey="a_full_retained_history_reopens_and_filters_from_the_keyboard"
dash=root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
fixtures=dash/"🧪️tests/🧫️fixtures/🧭️journeys"
fixture=fixtures/"🔣️.json"
history=json.loads(fixture.read_bytes())["retainedSessions"]

def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream,"sha256").hexdigest()

assert digest(binary)==dashboard["sha256"]
assert digest(jdriver)==driver["sha256"]
assert digest(fixture)==driver["materials"][str(fixture.relative_to(root))]
inputs=[binary,jdriver,Path(driver["log"]),probe,runner,*[guest/name for name in ("Image","initramfs","vfkit","bun-linux.zip","guest-musl","libstdc++.apk","libgcc.apk")],
        root/"package.json",root/"📋️project.json",dash/"🧪️tests/🧭️journeys/📦️packages/🦀️rust/Cargo.toml",
        *[path for path in fixtures.rglob("*") if path.is_file()]]
before={str(path):digest(path) for path in inputs}
env={key:value for key,value in os.environ.items() if not key.startswith("SEMIO_GUEST_")}
env.update(SEMIO_GUEST_DASHBOARD_HUMAN="1",SEMIO_GUEST_DASHBOARD_MEMORY="512",
           SEMIO_GUEST_DASHBOARD_PROBE=str(probe),SEMIO_GUEST_DASHBOARD_JOURNEY=journey,
           SEMIO_GUEST_DASHBOARD_BINARY=str(binary),SEMIO_GUEST_DASHBOARD_BINARY_SHA=dashboard["sha256"],
           SEMIO_GUEST_DASHBOARD_TEST_LOG=driver["log"],SEMIO_GUEST_DASHBOARD_DRIVER_SHA=driver["sha256"])
log=routes/"706d-dashboard-linux-retained-history.log"
with log.open("wb") as stream:
    run=subprocess.run([sys.executable,runner],env=env,stdout=stream,stderr=subprocess.STDOUT)
output=log.read_text()
run.check_returncode()
serial=Path(re.search(r"^guest serial (.+)$",output,re.MULTILINE)[1])
assert serial.parent.parent==guest and serial.name=="serial.log"
body=serial.read_text()
samples=dict(re.findall(r"^(en|de) \d+ retained tasks and (.+)$",body,re.MULTILINE))
assert set(samples)=={"en","de"}
assert "1 passed; 0 failed" in body and "SEMIO_LINUX_DASHBOARD_HUMAN_PASS" in body
assert before=={str(path):digest(path) for path in inputs}
memory=re.search(r"SEMIO_DASHBOARD_MEMORY total_kib=(\d+) min_available_kib=(\d+) oom_kills=(\d+)",body)
assert memory and memory[3]=="0"
receipt={"scope":"retained-executables-with-checked-live-fixture","source":dashboard["cut"],"dashboard":dashboard["sha256"],"driver":driver["sha256"],
         "retainedCount":history["count"],"archiveBytes":history["archiveBytes"],"samples":samples,
         "kernel":"Linux","target":dashboard["target"],"minimumAvailableKiB":int(memory[2]),
         "serial":str(serial),"serialSha256":digest(serial),"inputs":before}
(routes/"706d-dashboard-linux-retained-history.json").write_text(json.dumps(receipt,ensure_ascii=False,indent=2))
print(json.dumps({key:value for key,value in receipt.items() if key!="inputs"},ensure_ascii=False))
