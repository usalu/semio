"""🚀️ Submits one test file per Flow Cargo target to the fleet (`repo test-file --remote-only`, never local) and retries refusals until each target has a `test result:` line or a compile error. Usage: python3 rust-fleet-runner.py <minutes> [<name>...]"""
import ast, json, pathlib, re, subprocess, sys, threading, time

TICKET = pathlib.Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
OUT = TICKET / "🗑️generated" / "rust-fleet"
OUT.mkdir(parents=True, exist_ok=True)
ORDER = ["text", "list", "logic", "math", "dictionary", "bim", "draw", "primitive", "flow-inferences", "flow-unit-tests", "flow-editor"]
SHORT = lambda crate: re.sub(r"^semio-s-(plugin-flow-|artifact-flow-)", "", crate)


def targets():
    table = {}
    for key, files in json.loads((TICKET / "rust-fleet-targets.json").read_text()).items():
        crate, kind, target = ast.literal_eval(key)
        table[SHORT(crate) + (f"@{target}" if target else "")] = sorted(files)[0]
    rank = lambda name: (ORDER.index(name) if name in ORDER else len(ORDER) + name.startswith("brep"), name)
    return dict(sorted(table.items(), key=lambda item: rank(item[0])))


def verdict(text):
    if "test result:" in text:
        return "result"
    if re.search(r"^error(\[E\d+\])?: |could not compile", text, re.M) and "remote execution required" not in text:
        return "compile-error"
    return None


def reason(text):
    hits = re.findall(r"(?:no local run: |error: |fault: |exit status: )(.{0,220})", text)
    if hits:
        return hits[-1]
    lines = [line for line in text.splitlines() if line and not re.match(r"\[implementation\]|\[capacity\]|Run |The |Result |Die |Das ", line)]
    return lines[-1][:220] if lines else "no output"


pending = targets()
if len(sys.argv) > 2:
    pending = {name: pending[name] for name in sys.argv[2:]}
deadline = time.time() + 60 * int(sys.argv[1])
running, attempts, lock = {}, {}, threading.Lock()


def note(line):
    with lock, (OUT / "progress.log").open("a") as log:
        log.write(time.strftime("%H:%M:%S ") + line + "\n")


while (pending or running) and (running or time.time() < deadline):
    for name, (process, path) in list(running.items()):
        if process.poll() is None:
            continue
        del running[name]
        text = path.read_text(errors="replace")
        found = verdict(text)
        snapshot = re.findall(r"snapshot (sha256:[0-9a-f]+)", text)
        counts = re.findall(r"test result: .*", text)
        note(f"{name} attempt={attempts[name]} exit={process.returncode} {found or 'refused'} snapshot={snapshot[-1] if snapshot else '?'} :: {counts if counts else reason(text)}")
        if found:
            del pending[name]
    for name in list(pending):
        if len(running) >= 2 or time.time() >= deadline:
            break
        if name in running:
            continue
        attempts[name] = attempts.get(name, 0) + 1
        path = OUT / f"{name}-{attempts[name]}.log"
        with path.open("w") as log:
            running[name] = (subprocess.Popen(["repo", "test-file", "--remote-only", "--language=en", pending[name]], cwd=ROOT, stdout=log, stderr=subprocess.STDOUT), path)
        pending[name] = pending.pop(name)
    time.sleep(10)
note("runner end; unresolved: " + ", ".join(pending))
