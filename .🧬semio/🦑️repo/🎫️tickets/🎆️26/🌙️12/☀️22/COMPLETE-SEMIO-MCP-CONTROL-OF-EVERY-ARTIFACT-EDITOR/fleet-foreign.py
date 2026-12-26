"""🚧️ Ends the merged-tree requests when a worker loads an external crate that the lock files of live-next do not name, because new external crates are the user's decision: python3 fleet-foreign.py. Runs while fleet-view.sh runs."""
import glob, os, re, signal, subprocess, time

T = os.path.dirname(os.path.abspath(__file__))
R = os.path.abspath(T + "/../../../../../../..")
known = set()
for name in ("Cargo.lock", "🌎️hub/Cargo.lock"):
    for block in open(f"{R}/.cache/native-mcp/live-next/{name}", encoding="utf8").read().split("[[package]]")[1:]:
        if 'source = "' in block:
            known.add((re.search(r'name = "(.*?)"', block)[1], re.search(r'version = "(.*?)"', block)[1]))


def processes():
    rows = subprocess.run(["ps", "axww", "-o", "pid=,command="], capture_output=True, text=True).stdout.splitlines()
    return [(int(row.split(None, 1)[0]), row.split(None, 1)[1]) for row in rows if len(row.split(None, 1)) == 2]


while any(command.startswith("bash ") and "fleet-view.sh" in command for _, command in processes()):
    for log in glob.glob(T + "/🗑️generated/fleet/crates-view*-*.log"):
        foreign = set(re.findall(r"(?m)^ *Downloaded (\S+) v(\S+)", open(log, encoding="utf8", errors="replace").read())) - known
        if foreign:
            for pid, command in processes():
                if ("fleet-view.sh" in command and command.startswith("bash ")) or re.search(r"/repo fleet run .*crates-view[0-9]*-", command):
                    os.kill(pid, signal.SIGINT)
            raise SystemExit(f"NEW EXTERNAL CRATES in {os.path.basename(log)}: {sorted(foreign)}")
    time.sleep(5)
print("round ended, no new external crate was loaded")
