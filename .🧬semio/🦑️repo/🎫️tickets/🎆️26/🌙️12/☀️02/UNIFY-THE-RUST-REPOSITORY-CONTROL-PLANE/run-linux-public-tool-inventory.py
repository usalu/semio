"""🐧 Exercise the repository CLI and its package inventory inside a disconnected Linux guest."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
actor = Path(sys.argv[1]).resolve(strict=True)
plan = json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
assert plan["id"] == os.environ["SEMIO_HOST_CAPACITY_GRANT"] and plan["memoryMegabytes"] >= 1024
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("guest_fixture", ticket / "run-linux-owned-child-guest.py")
helpers = importlib.util.module_from_spec(spec)
spec.loader.exec_module(helpers)
registry = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json")
launcher = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json")
protocol = Path(json.loads((root / launcher).read_text())["language"]["protocol"])
script = br"""#!/bin/sh
set -eu
trap '/bin/busybox poweroff -f' EXIT
/bin/busybox mkdir -p /proc /sys /tmp /dev /home/fixture /w/.cache/b/t/m/nx
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
if ! test -c /dev/null; then /bin/busybox mount -t devtmpfs devtmpfs /dev; fi
cd /w
export HOME=/home/fixture SEMIO_TOOL_NODE=/bin/busybox SEMIO_WORKSPACE_ROOT=/w REPO_ROOT=/w PATH=/empty
store=/w/.cache/b/t/m/nx
for name in 0003 0002 0001 0000; do /bin/busybox mkdir -p "$store/$name/node_modules/nx/dist/bin"; done
printf 'KERNEL '; /bin/busybox uname -smr
for phase in early late missing no-interpreter; do
  case "$phase" in
    early) file="$store/0000/node_modules/nx/dist/bin/nx.js";;
    late) file="$store/0003/node_modules/nx/dist/bin/nx.js";;
    missing) file="";;
    no-interpreter) file="$store/0000/node_modules/nx/dist/bin/nx.js"; export SEMIO_TOOL_NODE=/empty/node;;
  esac
  if test -n "$file"; then printf 'fixture' > "$file"; fi
  for lang in en de; do
    /repo --repo /w --lang="$lang" tools list --json > /tmp/list
    printf 'BEGIN %s %s\n' "$phase" "$lang"
    /bin/busybox awk '/^  [{]$/ { row="" } { row=row $0 "\n" } /^  [}][,]?$/ && row ~ /"id": "nx"/ { printf "%s",row }' /tmp/list
    printf 'END\n'
    /repo --repo /w --lang="$lang" tools list > /tmp/text
    printf 'HEADER '; /bin/busybox head -n 1 /tmp/text
    printf 'TEXT '; /bin/busybox awk '$1=="nx" {print; count++} END {exit count!=1}' /tmp/text
  done
  if test -n "$file"; then /bin/busybox rm "$file"; fi
done
echo LINUX_TOOL_INVENTORY_PASS
"""
assets = {"probe":(script,0o100755), "w/package.json":(b'{"workspaces":[]}',0o100644), "w/📋️project.json":(b"{}",0o100644)}
for path in [registry, launcher, protocol]:
    assets["w/"+str(path)]=((root/path).read_bytes(),0o100644)
digest = helpers.digest(actor)
from linux_public_guest import boot
log = routes / ("linux-public-tool-inventory-"+digest[:12]+".log")
run, lines = boot(actor, assets, generated, 768, log)
assert run.returncode==0 and "LINUX_TOOL_INVENTORY_PASS" in lines, (run.returncode, lines[-15:], run.stderr[-300:])
rows=[]
for i,line in enumerate(lines):
    if not line.startswith("BEGIN "):continue
    _,phase,lang=line.split()
    stop=lines.index("END",i+1)
    row=json.loads("\n".join(lines[i+1:stop]).strip().removesuffix(","))
    offered=[path for path in row["tried"] if path.startswith("/w/.cache/b/t/m/nx/")]
    paths=[f"/w/.cache/b/t/m/nx/{n:04d}/node_modules/nx/dist/bin/nx.js" for n in range(4)]
    assert offered==(paths[:1] if phase=="early" else paths)
    chosen=paths[0] if phase=="early" else paths[-1] if phase=="late" else None
    assert (row["command"],row["prefix"])==(("/bin/busybox",[chosen]) if chosen else (None,[])), (phase,row)
    header=json.loads(assets["w/"+str(registry)][0])["messages"]["listHeader"][lang]
    assert lines[stop+1] == "HEADER "+header, (lang,lines[stop+1])
    fields=lines[stop+2].split()
    assert fields[:2]==["TEXT","nx"] and (fields[-2:]==["/bin/busybox",chosen] if chosen else fields[-1]=="-"), fields
    rows.append(dict(phase=phase,lang=lang,visits=len(offered),command=row["command"],text=True))
assert [(row["phase"],row["lang"]) for row in rows] == [(phase,lang) for phase in ("early","late","missing","no-interpreter") for lang in ("en","de")]
assert digest==helpers.digest(actor)
receipt=dict(actor=digest,target="aarch64-unknown-linux-musl",kernel=next(l for l in lines if l.startswith("KERNEL ")),
    fixture={str(p):hashlib.sha256(assets["w/"+str(p)][0]).hexdigest() for p in [registry,launcher,protocol]},cases=rows)
(routes/("linux-public-tool-inventory-"+digest[:12]+".json")).write_text(json.dumps(receipt,indent=2,ensure_ascii=False))
print(digest, receipt["kernel"],len(rows))
