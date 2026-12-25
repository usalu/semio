"""🏃️ Runs named tests of an already built mounted test binary, one at a time, without cargo.

Usage: l1-binary-tests.py <binary> <copy> <log-name> <exact test name>... Each runs through `repo capacity run` under LIMIT_SECONDS.
"""
import os, signal, subprocess, sys, time

binary, copy, name, *tests = sys.argv[1:]
ticket = os.path.dirname(os.path.abspath(__file__))
package = os.path.join(copy, "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️mounted/📦️packages/🦀️rust")
out = os.path.join(ticket, "🗑️generated")
environment = dict(os.environ, RUST_MIN_STACK="67108864", CARGO_MANIFEST_DIR=package)


def descendants(pid):
    rows = [tuple(map(int, row.split())) for row in subprocess.run(["ps", "-axo", "pid=,ppid="], capture_output=True, text=True).stdout.split("\n") if row.strip()]
    found = [pid]
    for parent in found:
        found += [child for child, of in rows if of == parent]
    return found


for index, test in enumerate(tests):
    path = os.path.join(out, f"{name}-{index}.txt")
    started = time.time()
    command = ["repo", "capacity", "run", f"--memory={os.environ.get('RASTER_MEMORY', '1280')}", "--cpu=1", "--", "/bin/sh", "-c", 'cd "$1" && shift && exec "$@"', "sh", package, binary, test, "--exact", "--nocapture", "--test-threads=1"]
    with open(path, "wb") as sink:
        child = subprocess.Popen(command, cwd=os.environ.get("CAPACITY_FROM", os.path.abspath(os.path.join(ticket, *[".."] * 7))), env=environment, stdout=sink, stderr=subprocess.STDOUT)
        try:
            code = child.wait(timeout=int(os.environ.get("LIMIT_SECONDS", "900")))
        except subprocess.TimeoutExpired:
            for pid in reversed(descendants(child.pid)):
                try:
                    os.kill(pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            child.wait()
            code = "timeout"
    print(f"{test} rc={code} seconds={int(time.time() - started)} log={path}", flush=True)
    for line in open(path, encoding="utf-8", errors="replace"):
        if line.startswith(("[probe", "[wasm32-sum]", "test result", "test ")) or "panicked at" in line:
            print(line.rstrip()[:700], flush=True)
