import os
import pathlib
import plistlib
import subprocess
import sys

home = pathlib.Path.home()
worktree = pathlib.Path.cwd()
ticket = pathlib.Path(__file__).parent
host = home / "Library/Application Support/semio/fleet/host/SemioFleetHost.app/Contents/MacOS/SemioFleetHost"
scope = sys.argv[2] if len(sys.argv) > 2 else "checkout"
if scope not in ("checkout", "store"):
    sys.exit("Expected checkout or store access scope")
label = f"tech.semio.fleet.host-access-probe.g1-m06{'.store' if scope == 'store' else ''}"
domain = f"gui/{os.getuid()}"
target = f"{domain}/{label}"
plist = ticket / "🗑️generated" / (label + ".plist")
program = "/bin/sh"
protected_file = (worktree / ".cache/f/machine.json" if scope == "checkout" else
                  pathlib.Path("/Volumes/semio-store/v1/origins/g1-m06/head.json"))

def launch(*arguments):
    return subprocess.run(
        ["/bin/launchctl", *arguments],
        capture_output=True,
        text=True,
        timeout=15,
    )

if worktree != pathlib.Path("/Users/ueli/Documents/semio") or not host.is_file():
    sys.exit("Exact signed g1-m06 host and checkout required")

action = sys.argv[1]
state = launch("print", target)
if action == "start" and state.returncode != 0:
    job = {
        "Label": label,
        "ProgramArguments": [str(host), program, "-c", 'exec 3< "$1"', "semio-access-probe", str(protected_file)],
        "RunAtLoad": False,
    }
    with plist.open("xb") as file:
        plistlib.dump(job, file)
    started = launch("bootstrap", domain, str(plist))
    if started.returncode != 0:
        plist.unlink()
        sys.exit(f"Probe bootstrap failed with status {started.returncode}")
    kicked = launch("kickstart", target)
    if kicked.returncode != 0:
        sys.exit(f"Probe kickstart failed with status {kicked.returncode}")
    state = launch("print", target)
elif action == "stop" and state.returncode == 0:
    if str(host) not in state.stdout or str(protected_file) not in state.stdout:
        sys.exit("Refusing to stop a different job")
    ended = launch("bootout", target)
    if ended.returncode != 0:
        sys.exit(f"Probe bootout failed with status {ended.returncode}")
    plist.unlink(missing_ok=True)
    state = launch("print", target)
elif action not in ("start", "status", "stop"):
    sys.exit("Expected start, status or stop")

if state.returncode == 0:
    if str(host) not in state.stdout or str(protected_file) not in state.stdout:
        sys.exit("Unexpected job at the probe label")
    for line in state.stdout.splitlines():
        if line.partition("=")[0].strip() in {"state", "runs", "last exit code", "pid"}:
            print(line.strip())
else:
    print("Probe is unloaded")
