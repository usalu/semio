"""🧺️ Runs one row of batch-3.json on a fleet worker instead of this Mac: python3 fleet-row.py <row> [<name filter of the tests> …]

The row moves to batch-fleet.json while it runs and returns to its place in batch-3.json when no worker started it within FLEET_MINUTES. Log, closing line and the line in night-checks.txt are those of batch-tests.py.
The complete test output comes from the returned cargo.log; the stream of a worker shortens it. Several filters are several runs.
Test builds of the crates of HEAVY ask for 4,000 MB and run two compilers at most. A test run without a single test is written as NO TEST RAN. Copies of live-next are marked in report-live-tree.md. Each clone has a first worker of its own and others of the same line after it (HOME): a build folder reused for another source has mixed crates of both (g1-m07, 24 December).
A worker takes one name filter and neither --nocapture nor --no-fail-fast; what is left out is named in the log. A source folder is sent again only when something in it changed since its copy; digest and time stand in fleet-sources.json. Rows of the merged tree always use the copy its last round was checked from (gateway.digest).
"""
import fcntl, json, os, re, subprocess, sys, threading, time

T = os.path.dirname(os.path.abspath(__file__))
G, R = T + "/🗑️generated", os.path.abspath(T + "/../../../../../../..")
OPEN, TAKEN, SOURCES, PLACES = (f"{G}/editors/{name}.json" for name in ("batch-3", "batch-fleet", "fleet-sources", "fleet-places"))

HOME = {"retire-src": "g1-m16 g1-m21 g1-m11", "retire-bt": "g1-m16 g1-m21 g1-m11", "gateway-src": "g1-m16 g1-m21 g1-m11", "gateway-rev": "g1-m16 g1-m21 g1-m11", "digest": "g1-m16 g1-m21 g1-m11", "final-src": "g1-m16 g1-m21 g1-m11", "gw-window": "g1-m16 g1-m21 g1-m11", "turn-src": "g1-m21 g1-m16 g1-m11", "store-b": "g1-m21 g1-m16 g1-m11", "store-b3": "g1-m21 g1-m16 g1-m11", "store-b2": "g1-m21 g1-m16 g1-m11", "store-gw": "g1-m21 g1-m16 g1-m11", "base-b": "g1-m21 g1-m16 g1-m11"}
LATER = ["digest", "final-src", "gw-window", "store-b2", "store-gw", "base-b"]
HEAVY = re.compile(r"semio-os-mcp(?!-wire)|semio-plugin-interpreter|semio-plugin-document-media|semio-plugin-instance-ladders")
VIEW = "g1-m13 g1-m17 g1-m20 g1-m22 g1-m15 g1-m18 g1-m07 g1-m11"
FOLDERS = {"view": ".cache/live-tree/view"}
NEXT = ("live-next", "preview-src", "design-b-dry", "design-b-guest", "design-b-base", "guard-red-compaction", "guard-red-save", "replay-stall-probe")


def home(clone):
    return os.environ.get("FLEET_HOME") or (VIEW if clone in FOLDERS else "g1-m18 g1-m15 g1-m16 g1-m02 g1-m07" if clone in NEXT else HOME.get(clone, "g1-m16 g1-m21 g1-m11"))


def read(path, empty):
    return json.load(open(path, encoding="utf8")) if os.path.exists(path) else empty


def write(path, value):
    with open(f"{path}.fleet-new", "w", encoding="utf8") as target:
        target.write(json.dumps(value, ensure_ascii=False, indent=1))
    os.replace(f"{path}.fleet-new", path)


def copied(clone, folder):
    known = read(SOURCES, {}).get(clone)
    if not isinstance(known, list):
        return folder
    digest, taken = known
    skipped = [word for name in (".git", ".cache", "node_modules", "target") for word in ("-name", name, "-o")][:-1]
    stamp = f"{G}/fleet/copied-{clone}"
    open(stamp, "w").close()
    os.utime(stamp, (taken, taken))
    changed = subprocess.run(["find", f"{R}/{folder}", "(", *skipped, ")", "-prune", "-o", "-newercm", stamp, "-print", "-quit"], capture_output=True, text=True).stdout.strip()
    return folder if changed else digest


def move(name, origin, target):
    with open(G + "/fleet/rows.lock", "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        row = next((entry for entry in read(origin, []) if entry[0] == name), None)
        if row is None:
            sys.exit(f"{name} is not in {os.path.basename(origin)}")
        others, places = [entry for entry in read(target, []) if entry[0] != name], read(PLACES, {})
        if target == OPEN:
            at = min(places.get(name, 0), len(others))
        else:
            write(PLACES, {**places, name: [entry[0] for entry in read(origin, [])].index(name)})
            at = len(others)
        write(target, others[:at] + [row] + others[at:])
        write(origin, [entry for entry in read(origin, []) if entry[0] != name])
        return row


def words(arguments, chosen):
    split = arguments.index("--") if "--" in arguments else len(arguments)
    cargo, tests = arguments[1:split], [word for word in arguments[split + 1:] if not word.startswith("-")]
    packages = [cargo[at + 1] for at, word in enumerate(cargo) if word == "-p"]
    manifest = cargo[cargo.index("--manifest-path") + 1] if "--manifest-path" in cargo else "Cargo.toml"
    known = {"-p", *packages, "--manifest-path", manifest, "--offline", "--no-fail-fast", "--keep-going", "--lib", "--tests"}
    if set(cargo) - known:
        sys.exit(f"not possible on a worker: {' '.join(sorted(set(cargo) - known))}")
    if chosen is None and len(tests) > 1:
        sys.exit(f"name one filter: {' '.join(tests)}")
    name = chosen or (tests[0] if tests else None)
    left = [word for word in arguments if word in ("--no-fail-fast", "--nocapture")]
    return [f"--action={arguments[0]}", "--configuration=prototype", f"--packages={','.join(packages)}", *(["--lib"] if "--lib" in cargo else []), *(["--tests"] if "--tests" in cargo else []), *([f"--filter={name}"] if name else []), os.path.dirname(manifest) or "."], left


def mark(state, condition):
    subprocess.run([sys.executable, T + "/next-state.py", state, condition])
    return "fleet session copies" in open(T + "/report-live-tree.md", encoding="utf8").readline()


def freed(log, start):
    end = time.time() + 900
    def read_whole(text):
        packs = re.findall(rb"source: pack (\d+) of (\d+) sent", text)
        return b"source: sent" in text or bool(packs) and packs[-1][0] == packs[-1][1]

    while time.time() < end and not read_whole(open(log, "rb").read()[start:]):
        time.sleep(2)
    mark("free: the fleet session has its copy", "fleet session copies")


def run(name, row, arguments, left):
    log, folder = f"{G}/{row[1]}", FOLDERS.get(row[2], f".cache/native-mcp/{row[2]}")
    source, began, result = open(f"{G}/fleet/gateway.digest").read().strip() if row[2] == "view" else copied(row[2], folder), time.time(), f".cache/f/remote-operations/day/{name}-{time.strftime('%H%M%S')}"
    os.makedirs(os.path.dirname(log), exist_ok=True)
    with open(log, "ab") as output:
        output.write(f"\n=== fleet run {time.strftime('%T')} from {row[2]}, left out: {' '.join(left) or '-'} ===\n".encode())
        start = output.tell()
    if row[2] == "live-next" and source == folder:
        while not mark("in use: fleet session copies", "live-next: free"):
            time.sleep(5)
        release = threading.Thread(target=freed, args=(log, start), daemon=True)
        release.start()
    heavy = row[4][0] == "test" and any(HEAVY.match(word) for word in row[4])
    done = subprocess.run([sys.executable, T + "/fleet-try.py", log, os.environ.get("FLEET_MINUTES", "90"), *(["--memory=4000"] if heavy else []), "cargo", "carried", *(["--parallelism=2"] if heavy else []), f"--source={source}", *arguments[:-1], f"--output={result}", arguments[-1]], cwd=R, env={**os.environ, "FLEET_WORKERS": home(row[2])})
    text = open(log, "rb").read()[start:].decode("utf8", "replace")
    sent = re.findall(r"--source=([0-9a-f]{64})", text)
    if sent and source == folder:
        write(SOURCES, {**read(SOURCES, {}), row[2]: [sent[-1], began]})
    if done.returncode != 0 and not re.search(r"running on g1-|ended with status \d", text):
        return None
    path = f"{R}/{result}/cargo.log"
    full = open(path, "rb").read().decode("utf8", "replace") if os.path.exists(path) else text
    at = re.search(r"^running \d+ tests?$", full, re.M)
    if at:
        with open(log, "ab") as output:
            output.write(f"--- test output from {result}/cargo.log ---\n{full[at.start():]}\n".encode())
    ended = re.findall(r"ended with status (\d+)", text) or re.findall(r"ended with exit code (\d+)", text)
    return text, full, int(ended[-1]) if ended else 0


def main():
    name, filters = sys.argv[1], sys.argv[2:] or [None]
    row = next((entry for entry in read(OPEN, []) if entry[0] == name), None) or sys.exit(f"{name} is not open")
    if row[2] not in HOME:
        print(f"{time.strftime('%T')} {name}: clone {row[2]} is not in HOME, it goes to {home(row[2])}", flush=True)
    runs = [words(row[4], chosen) for chosen in filters]
    move(name, OPEN, TAKEN)
    began, results = time.time(), []
    for arguments, left in runs:
        result = run(name, row, arguments, left)
        if result is None:
            move(name, TAKEN, OPEN)
            sys.exit(f"{name}: no worker started it, the row is open again")
        results.append(result)
    full, code = "\n".join(result[1] for result in results), max(result[2] for result in results)
    with open(f"{G}/{row[1]}", "ab") as output:
        output.write(f"batch: exit {code}\n".encode())
    passed = sum(map(int, re.findall(r"^test result: \w+\. (\d+) passed", full, re.M)))
    red = re.findall(r"^test (\S+) \.\.\. FAILED", full, re.M)
    broken = sorted(set(re.findall(r"could not compile `([^`]+)`", full)))
    worker = " ".join(sorted({found for result in results for found in re.findall(r"(?:running on|accepted by) (g1-\w+)", result[0])}))
    lanes = [re.findall(r"building in lane \S+ \((\w+)\)", result[1]) for result in results]
    trust = "" if all(kinds and set(kinds) == {"new"} for kinds in lanes) else f" | build folder reused on the worker of {row[2]}"
    if row[4][0] == "test" and code == 0 and passed + len(red) == 0:
        code = f"NO TEST RAN (filter {' '.join(str(chosen) for chosen in filters if chosen) or ' '.join(word for word in row[4][row[4].index('--') + 1:]) if '--' in row[4] else '-'}), exit 0"
    line = f"batch {name}: exit {code} | {round((time.time() - began) / 60)} min | passed {passed}, failed {len(red)} {' '.join(red)[:260]} | does not compile: {' '.join(broken) or '-'} | on {worker}{trust}"
    with open(G + "/editors/night-checks.txt", "a", encoding="utf8") as target:
        target.write(f"{time.strftime('%T')} {line}\n")
    write(TAKEN, [entry for entry in read(TAKEN, []) if entry[0] != name])
    print(line)


main()
