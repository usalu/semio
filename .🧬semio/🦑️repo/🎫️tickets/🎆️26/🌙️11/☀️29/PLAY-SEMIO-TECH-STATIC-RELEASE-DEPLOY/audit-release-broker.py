"""🔎 Inspect broker routing for live Rust units under the retained Play release."""
import re
import subprocess

ROWS = subprocess.check_output(
    ["/bin/ps", "-axww", "-o", "pid=,ppid=,command="], text=True
).splitlines()
PROCESSES = {}
for row in ROWS:
    pid, parent, command = row.strip().split(None, 2)
    PROCESSES[int(pid)] = (int(parent), command)

root = next(
    (
        pid
        for pid, (_, command) in PROCESSES.items()
        if any(lane in command for lane in ("/sp/p/", "/sr/r/"))
        and "repo --tool=semio run @semio-tech/semio-tech-play:build" in command
        and "📜️script.ts repo --tool=semio" in command
    ),
    None,
)
if root is None:
    print("No active frozen Play build.")
    raise SystemExit(0)

def compiler_chain(pid):
    chain = []
    while pid in PROCESSES and pid != 1:
        parent, command = PROCESSES[pid]
        if pid == root:
            return chain
        chain.append(command)
        pid = parent
    return None

def value(environment, name):
    match = re.search(r"(?:^|\s)" + re.escape(name) + r"=(\S+)", environment)
    return match.group(1) if match else None

for pid, (_, command) in PROCESSES.items():
    crate = re.search(r"\brustc --crate-name ([A-Za-z0-9_]+)", command)
    chain = compiler_chain(pid) if crate else None
    if chain is None:
        continue
    scheduler = any("semio-build-scheduler" in entry for entry in chain)
    environment = subprocess.run(
        ["/bin/ps", "eww", "-p", str(pid), "-o", "command="],
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        text=True,
        check=False,
    ).stdout
    pass_id = value(environment, "SEMIO_BUILD_PASS")
    mode = value(environment, "SEMIO_OFFLOAD")
    print(
        f"{pid} {crate.group(1)} "
        f"scheduler={scheduler} "
        f"broker={bool(value(environment, 'SEMIO_BUILD_BROKER'))} "
        f"pass={pass_id if pass_id and re.fullmatch(r'[A-Za-z0-9_-]+', pass_id) else 'missing'} "
        f"offload={mode if mode in ('never', 'distribute', 'auto', 'always') else 'unset'}"
    )
