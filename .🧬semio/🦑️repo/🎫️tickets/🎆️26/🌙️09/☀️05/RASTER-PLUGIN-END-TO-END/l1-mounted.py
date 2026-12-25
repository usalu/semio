"""🛬️ Builds the raster mounted test crate of a copy once, then runs every matching test on its own under a time limit.

Usage: l1-mounted.py <copy> <log-name> <name filter>... (filters in the order to run). Needs a build slot; LIMIT_SECONDS bounds one test.
"""
import os, re, signal, subprocess, sys, time

copy, name, *filters = sys.argv[1:]
ticket = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(ticket, *[".."] * 7))
manifest = os.path.join(copy, "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml")
out = os.path.join(ticket, "🗑️generated")
os.makedirs(out, exist_ok=True)
environment = dict(os.environ, SEMIO_OFFLOAD="never", SEMIO_UNIT_CACHE_REMOTE="off", RUST_MIN_STACK="67108864")
command = ["repo", "capacity", "run", f"--memory={os.environ.get('RASTER_MEMORY', '1536')}", "--cpu=2", "--", "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--",
           "test", "--no-fail-fast", "--lib", "--manifest-path", manifest, "-p", "semio-s-artifact-raster-raster-editor-mounted-tests"]


def descendants(pid):
    rows = [tuple(map(int, row.split())) for row in subprocess.run(["ps", "-axo", "pid=,ppid="], capture_output=True, text=True).stdout.split("\n") if row.strip()]
    found = [pid]
    for parent in found:
        found += [child for child, of in rows if of == parent]
    return found


def run(arguments, log, limit=None):
    path = os.path.join(out, f"{log}.txt")
    with open(path, "wb") as sink:
        child = subprocess.Popen(command + arguments, cwd=root, env=environment, stdout=sink, stderr=subprocess.STDOUT)
        try:
            code = child.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            for pid in reversed(descendants(child.pid)):
                try:
                    os.kill(pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            child.wait()
            code = "timeout"
    return code, path, open(path, encoding="utf-8", errors="replace").read()


code, path, text = run(["--no-run"], f"{name}-build")
print(f"build rc={code} log={path}", flush=True)
if code != 0:
    print("\n".join(re.findall(r"(?m)^error(?:\[E|: ).*(?:\n.*){0,8}", text))[:8000])
    sys.exit(1)
if not filters:
    sys.exit(0)
code, path, text = run(["--", "--list"], f"{name}-list")
listed = re.findall(r"(?m)^(\S+): test$", text)
tests = list(dict.fromkeys(test for wanted in filters for test in listed if wanted in test))
print(f"tests: {tests}", flush=True)
for index, test in enumerate(tests):
    started = time.time()
    code, path, text = run(["--", "--exact", test, "--nocapture"], f"{name}-{index}", int(os.environ.get("LIMIT_SECONDS", "900")))
    print(f"{test} rc={code} seconds={int(time.time() - started)} log={path}", flush=True)
    shown = text[text.find("running 1 test"):] if "running 1 test" in text else text[-4000:]
    print(shown[:6000], flush=True)
