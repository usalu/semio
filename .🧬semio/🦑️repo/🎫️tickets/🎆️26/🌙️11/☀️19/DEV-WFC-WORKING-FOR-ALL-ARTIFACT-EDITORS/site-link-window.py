"""🪟️ Builds the site's core only while the test chain executes tests: waits for that phase, starts, stops when the chain compiles again,
and repeats until the core is linked. Finished units stay in the lane. The link itself is never stopped, nor anything below it, except
at the disk floor. Once the chain log given third names its last run as done, the machine belongs to this build and nothing stops it.
Nothing is synced: `serve2` is built as it is. Usage: site-link-window.py <log folder> [floor GB [chain log]]; the project's hard limit is 13.5 GB."""
import glob
import os
import shutil
import signal
import subprocess
import sys
import time

logs, floor = sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 17.0
home = os.path.expanduser("~")
chain_log = sys.argv[3] if len(sys.argv) > 3 else ""
lane = f"{home}/.cache/semio-wfc/serve2/.cache/b/r/m/u/l/*/wasm32-wasip2/release/build"
command = ["repo", f"--repo={home}/.cache/semio-wfc/serve2", "cargo", "--store=shared", "--configuration=release", "--", "build", "--offline", "--manifest-path",
           f"{home}/.cache/semio-wfc/serve2/🌎️hub/Cargo.toml", "-p", "semio-hub-wfc-component", "--target", "wasm32-wasip2", "--profile", "release",
           "--message-format=json-render-diagnostics", "--jobs", "8"]
environment = {k: v for k, v in os.environ.items() if not k.startswith(("SEMIO", "NX", "CARGO")) and k != "REPO_ROOT"}
environment.update(SEMIO_LANGUAGE="en", SEMIO_OFFLOAD="never", SEMIO_REPO_SELF_REINSTALL="off", SEMIO_UNIT_CACHE_REMOTE="off", LC_ALL="en_US.UTF-8")


def say(text):
    print(f"{time.strftime('%T')} {text} | free {shutil.disk_usage('/System/Volumes/Data').free / 1e9:.1f} GB", flush=True)


def owned():
    try:
        with open(chain_log, encoding="utf-8", errors="replace") as handle:
            return "wfc2d-6 done" in handle.read()
    except OSError:
        return False


def processes():
    text = subprocess.run(["ps", "-axo", "pid=,ppid=,rss=,command="], capture_output=True, text=True, errors="replace").stdout
    rows = [line.split(None, 3) for line in text.splitlines()]
    return [r for r in rows if len(r) == 4]


def below(rows, roots):
    found = set(roots)
    while True:
        new = {r[0] for r in rows if r[1] in found} - found
        if not new:
            return [r for r in rows if r[0] in found]
        found |= new


def chain(rows):
    """Whether the test chain compiles and whether it runs a test binary."""
    roots = [r[0] for r in rows if r[3].split()[0].endswith("/cargo") and "semio-wfc/tree2" in r[3]]
    tree = below(rows, roots)
    compiling = any("rustc --crate-name" in r[3] or r[3].split()[0].endswith("/rustc") and "--crate-name" in r[3] for r in tree)
    testing = any("/.cache/b/r/m/u/l/" in r[3].split()[0] and "/out/" in r[3].split()[0] and "build-script" not in r[3].split()[0] for r in tree)
    return bool(roots), compiling, testing


child = None
started = empty = 0.0
peak = 0
link_from = link_to = None


def stop(why):
    global child
    say(f"stop: {why}")
    for sent in (signal.SIGTERM, signal.SIGKILL):
        try:
            os.killpg(child.pid, sent)
        except (ProcessLookupError, PermissionError):
            break
        try:
            child.wait(timeout=10)
        except subprocess.TimeoutExpired:
            pass
    child = None


signal.signal(signal.SIGTERM, lambda *_: (child and stop("cancelled"), sys.exit(130)))
say("waiting for a test phase")
exclusive = halved = False
while True:
    rows = processes()
    if not exclusive and owned():
        exclusive = True
        say("the chain is done: the machine is this build's until the link")
    if not halved and len(glob.glob(f"{lane}/semio-*wfc*/*/out/*.rlib")) >= 45:
        halved = True
        say("HALF: 45 wfc libraries are built")
    alive, compiling, testing = chain(rows)
    empty = 0.0 if alive else empty or time.time()
    free = shutil.disk_usage("/System/Volumes/Data").free / 1e9
    if child is None:
        if free >= floor + 0.3 and (exclusive or not compiling and (testing or empty and time.time() - empty > 45)):
            out, err = open(f"{logs}/core.jsonl", "wb"), open(f"{logs}/core.err", "wb")
            child = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=out, stderr=err, start_new_session=True, env=environment)
            started = time.time()
            say("start: " + ("exclusive" if exclusive else "tests executing" if testing else "no test run alive"))
    else:
        mine = below(rows, [str(child.pid)])
        linking = [r for r in mine if "--crate-name semio_hub_wfc_component " in r[3]]
        if linking:
            now = time.time()
            if link_from is None:
                say("LINK running: it is not stopped any more")
            link_from, link_to = link_from or now, now
            peak = max(peak, sum(int(r[2]) for r in below(rows, [r[0] for r in linking])))
        code = child.poll()
        if code is not None:
            say(f"build ended with {code} after {int(time.time() - started)} s")
            if link_from:
                say(f"link unit: {int(link_to - link_from)} s, peak {peak / 1024:.0f} MB resident")
            sys.exit(code)
        if free < floor:
            stop(f"free disk below {floor:.0f} GB")
        elif compiling and not link_from and not exclusive:
            stop(f"the chain compiles again (ran {int(time.time() - started)} s)")
    time.sleep(3)
