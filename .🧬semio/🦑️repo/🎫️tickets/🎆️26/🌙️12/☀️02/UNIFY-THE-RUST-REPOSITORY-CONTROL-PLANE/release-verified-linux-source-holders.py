"""🔓 Release owned cross-platform Source hold processes once the frozen Linux proof survives."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys

sys.dont_write_bytecode = True
from guest_capsule_archive import capsule_file

parser = argparse.ArgumentParser()
parser.add_argument("root", type=Path)
parser.add_argument("prior")
parser.add_argument("successor")
parser.add_argument("--successor-holder", type=Path)
parser.add_argument("--prior-holder", type=Path, action="append", default=[])
parser.add_argument("--windows-seal", type=Path)
args = parser.parse_args()
root = args.root.resolve(strict=True)
prior, successor = args.prior, args.successor
assert prior != successor and all(re.fullmatch(r"[a-f0-9]{12}", cut) for cut in (prior, successor))
routes = Path(__file__).parent/"🗑️generated/routes"
base = root/".cache/s"
previous = base/prior


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def command(pid):
    return subprocess.run(["/bin/ps","-p",str(pid),"-o","command="],
                          capture_output=True,text=True,timeout=10).stdout.strip()


def holds(pid, cut):
    observed = command(pid)
    return "hold-qualifying-cut.ts" in observed and observed.endswith(" "+str(root)+" "+cut)


def load(cut, suffix):
    return json.loads((routes/(cut+"-"+suffix)).read_bytes())


source = digest(previous/".snapshot.rows")
assert source.startswith(prior)
compiled = load(prior,"linux-subject.json")
guest = load(prior,"linux-capsule-verified.json")
assert compiled["cut"] == source == guest["source"]
assert compiled["sha256"] == guest["binary"] == digest(Path(compiled["binary"]))
assert guest["exit"] == guest["virtualizerExit"] == 0 and not guest["failures"]
serial = Path(guest["serial"])
assert digest(serial) == guest["serialSha256"]
with capsule_file(serial.with_name("probe-initrd")) as boot:
    assert digest(boot) == guest["capsuleSha256"]
next_hold = (json.loads(args.successor_holder.read_bytes()) if args.successor_holder else
             load(successor, "cross-source-custody.log"))
assert next_hold["source"] == digest(base/successor/".snapshot.rows")
assert holds(next_hold["pid"], successor)
windows = None
if args.windows_seal:
    seal = json.loads(args.windows_seal.read_bytes())
    subject = load(prior, "windows-subject.json")
    independent = load(prior, "windows-rebuild-verified.json")
    executable = Path(subject["binary"])
    assert subject["cut"] == seal["receipt"]["digest"] == source
    assert subject["lock"] == seal["materials"]["Cargo.lock"]
    assert subject["source"]["sealSha256"] == digest(args.windows_seal)
    assert subject["source"] == independent["source"]
    assert subject["target"] == "x86_64-pc-windows-gnullvm" and subject["profile"] == "release"
    assert subject["bytes"] == independent["bytes"] == executable.stat().st_size
    assert subject["sha256"] == independent["sha256"] == digest(executable)
    fixture = "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧪️tests/🚪️public-process/"
    for member in ("🟦️.ts", "mcp-port.json", "mcp-dry-run.json"):
        relative = fixture + member
        assert digest(base/successor/relative) == digest(previous/relative) == seal["materials"][relative]
    windows = {"sha256": subject["sha256"], "fixtureSource": str(base/successor),
               "sealSha256": subject["source"]["sealSha256"]}
owned = set()
for path in (*routes.glob(prior+"-cross-source-custody*.log"),*args.prior_holder):
    row = json.loads(path.read_bytes())
    assert row["source"] == source
    owned.add(row["pid"])
observed = subprocess.run(["/usr/sbin/lsof","-b","-nP","-Fpn"],capture_output=True,text=True,timeout=30)
assert observed.returncode == 0
assert not any(line == "n"+str(previous) or line.startswith("n"+str(previous)+"/")
               for line in observed.stdout.splitlines()), "A process is reading the previous Source"
running = subprocess.check_output(["/bin/ps","-axo","pid=,command="],text=True,timeout=10)
for row in running.splitlines():
    number, arg = row.strip().split(maxsplit=1)
    if int(number) not in owned and int(number) != os.getpid():
        assert str(previous) not in arg, "A foreign process still names the previous Source"
assert holds(next_hold["pid"], successor)
stopped = []
for pid in sorted(owned):
    if not command(pid):
        continue
    assert holds(pid,prior), "The recorded holder now belongs to another operation"
    os.kill(pid,signal.SIGTERM)
    stopped.append(pid)
print(json.dumps({"source":source,"preservedElf":compiled["sha256"],"preservedCapsule":guest["capsuleSha256"],
                  "preservedWindows":windows,"successorHolder":next_hold["pid"],"stoppedHolders":stopped,
                  "externalOpenPaths":[]},indent=2))
