"""🐹 Exercise a public granted tool verification and its child in a disconnected Linux guest."""
import hashlib
import json
import os
from pathlib import Path
import sys

sys.dont_write_bytecode = True
from linux_public_guest import boot

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
actor = Path(sys.argv[1]).resolve(strict=True)
capacity = json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
waiting = sys.argv[2:] == ["--wait-cancel"]
memory = 768 if waiting else 4608
assert capacity["id"] == os.environ["SEMIO_HOST_CAPACITY_GRANT"] and capacity["memoryMegabytes"] >= memory+256
root = Path.cwd()
framework = Path("🧰️framework")
process = framework / "🔨️modules/🏃️process"
modules = framework / "🛍️products/🦑️repo/🔨️modules"
launcher = modules / "🚀️launcher/🗂️registry/🔣️.json"
toolchains = process / "🏗️build/🧰️toolchains/🔣️.json"
inputs = [launcher, Path(json.loads(launcher.read_bytes())["language"]["protocol"]), toolchains,
    modules / "🚀️launcher/📦️workspaces/🧬️schema/🔣️.json", modules / "📚️library/🏗️build/🧰️tool-setup/🔣️.json",
    modules / "📚️library/🏗️build/🔣️policy.json", process / "🏗️build/🌡️host-capacity/🧬️schema/🔣️.json",
    process / "🧰️tools/🔣️.json"]
assets = {"w/"+str(path):(path.read_bytes(),0o100644) for path in inputs}
assets["w/package.json"]=(b'{"workspaces":[]}',0o100644)
assets["w/📋️project.json"]=(b"{}",0o100644)
record = json.loads((routes/"linux-capacity-actor.json").read_bytes())
initializer = Path(record["actor"]).read_bytes()
hashbytes = lambda data: hashlib.sha256(data).hexdigest()
assert hashbytes(initializer)==record["sha256"]
assets["initialize"]=(initializer,0o100755)
go = json.loads(assets["w/"+str(toolchains)][0])["go"]["tool"]
version = go["version"]
host = "linux-arm64"
dist = next(row for row in go["distributions"] if row["host"]==host)
archive = dist["sha256"]
home = f"/w/.cache/b/t/m/native/go/{version}/{host}-{archive[:16]}"
go_body=f"#!/bin/sh\nprintf '%s\\n' \"$SEMIO_HOST_CAPACITY_GRANT\" >> /tmp/probes\nprintf 'go version go{version} linux/arm64\\n'\n".encode()
files={"bin/go":go_body,"bin/gofmt":b"#!/bin/sh\nexit 0\n"}
for name, body in files.items():
    assets[home.lstrip("/")+"/"+name]=(body,0o100755)
receipt=dict(owner="workspace:native-tools",identity=f"go:{version}:{host}:{archive}",files={name:hashbytes(body) for name,body in files.items()})
assets[home.lstrip("/")+"/.toolchain.json"]=(json.dumps(receipt).encode(),0o100644)
script=r"""#!/bin/sh
set -eu
trap '/bin/busybox poweroff -f' EXIT
b=/bin/busybox
$b mkdir -p /proc /sys /tmp /dev /home/fixture
$b mount -t proc proc /proc
$b mount -t sysfs sysfs /sys
if ! test -c /dev/null; then $b mount -t devtmpfs devtmpfs /dev; fi
cd /w
export SEMIO_RUNTIME_MIRROR=http://127.0.0.1:1 SEMIO_FLEET_FETCH=off
export HOME=/home/fixture PATH=/bin REPO_ROOT=/w SEMIO_WORKSPACE_ROOT=/w SEMIO_HOST_CAPACITY_DIRECTORY=/gate SEMIO_REPO_PROFILE=1
/initialize --init /gate
printf 'KERNEL '; $b uname -smr
for phase in installed corrupt; do
  if test "$phase" = corrupt; then echo '# changed' >> '@HOME@/bin/gofmt'; fi
  for lang in en de; do
    status=0
    echo "VERIFY $phase $lang"
    ($b sleep 3; $b timeout -s TERM 4 /repo --repo /w --lang=en capacity status --json >/tmp/cap.json 2>/tmp/cap.err || true; $b cat /tmp/cap.json; $b cat /tmp/cap.err; $b cat /gate/queue/*.json; $b cat /proc/loadavg; $b cat /proc/meminfo | $b head -n 3) &
    monitor=$!
    $b timeout -s TERM 22 /repo --repo /w --lang="$lang" tools verify go > /tmp/result 2>/tmp/trace || status=$?
    kill "$monitor" 2>/dev/null || true
    wait "$monitor" 2>/dev/null || true
    echo "BEGIN $phase $lang $status"
    $b cat /tmp/result
    $b cat /tmp/trace
    echo END
    if test "$phase" = installed; then test "$status" = 0; else test "$status" = 1; fi
    $b grep -q tools.verify.native-version.served /tmp/trace
    if $b grep -q door.runtime /tmp/trace; then exit 1; fi
    test -z "$($b find /gate/grants /gate/queue -name '*.json')"
  done
done
test "$($b wc -l </tmp/probes)" -eq 2
test "$($b grep -c . /tmp/probes)" -eq 2
echo LINUX_PUBLIC_GO_PASS
""".replace("@HOME@",home).encode()
if waiting:
    script = (ticket/"linux-go-queued-cancel.sh").read_bytes()
assets["probe"]=(script,0o100755)
sha = hashbytes(actor.read_bytes())
stem=("linux-public-go-cancel-" if waiting else "linux-public-go-")+sha[:12]
log=routes/(stem+".log")
run, lines = boot(actor, assets, generated, memory, log)
if waiting:
    assert run.returncode == 0 and "LINUX_PUBLIC_GO_CANCEL_PASS" in lines, (log,lines[-18:])
    assert all(any(line.endswith("CANCEL "+lang+" 130") for line in lines) for lang in ("en","de"))
    assert any("Waiting for host capacity" in l for l in lines) and any("Warte auf Hostkapazität" in l for l in lines)
    assert sha == hashbytes(actor.read_bytes())
    (routes/(stem+".json")).write_text(json.dumps(dict(actor=sha,kernel=next(l for l in lines if l.startswith("KERNEL ")),
        locales=["en","de"],exit=130,queued=True,probes=0,ownedRowsAfter=0),indent=2))
    print(stem,"English and German queued cancellation verified")
    sys.exit(0)
assert run.returncode==0 and "LINUX_PUBLIC_GO_PASS" in lines,(log,lines[-23:],run.stderr[-600:])
cases=[]
for phase in ("installed","corrupt"):
    for lang in ("en","de"):
        start=lines.index(f"BEGIN {phase} {lang} {int(phase=='corrupt')}")
        block=lines[start+1:lines.index("END",start+1)]
        assert ("Laufzeit: natives Repo" if lang=="de" else "Runtime: native Repo") in block
        assert any("tools.verify.native-version.probe" in line for line in block)==(phase=="installed")
        cases.append(dict(phase=phase,language=lang,exit=int(phase=="corrupt")))
assert sha==hashbytes(actor.read_bytes())
(routes/("linux-public-go-"+sha[:12]+".json")).write_text(json.dumps(dict(actor=sha,initializer=record["sha256"],
    kernel=next(l for l in lines if l.startswith("KERNEL ")),inputs={str(p):hashbytes(assets["w/"+str(p)][0]) for p in inputs},cases=cases),indent=2,ensure_ascii=False))
print(sha,cases)
