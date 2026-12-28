"""For each machine that publishes nothing: lists its worktree over the read-only mesh verb `listing`, compares size and time with live, and copies what is newer or missing over `read`; resumable, one call at a time. Nothing is written on a machine or to live.

Usage: nice python3 store-unpublished-save.py g1-m06 g1-m02 …   (stop: create ~/.local/share/semio/lost-all-2026-12-26/STOP)"""
import base64, datetime, glob, hashlib, json, os, signal, subprocess, sys, time

ROOT = "/Users/ueli/Documents/semio"
HERE = os.path.dirname(os.path.abspath(__file__))
LOGS = HERE + "/🗑️generated/day-1226/store"
BASE = os.path.expanduser("~/.local/share/semio/lost-all-2026-12-26")
STOP = BASE + "/STOP"
HEADS = "/Users/Shared/semio-store/v1/heads"
TABLE = HERE + "/store-unpublished-machines-2026-12-27.md"
SKIP = {".git", "node_modules", "target", "dist", ".cache", "🗑️generated", "🤖️generated", ".venv", "__pycache__", ".nx"}
TOLERANT = {"g1-m12": 1, "g1-m05": 3}
FLOOR = 25 * 1000 ** 3
APPROVAL = 2 * 1000 ** 3
BATCH_BYTES = 3_000_000
READ_PATHS = 200
LIST_DIRS = 1000


class Halt(Exception):
    pass


class GiveUp(Exception):
    pass


def say(text):
    with open(LOGS + "/unpublished-save.log", "a") as log:
        log.write(time.strftime("%d %H:%M:%S ") + text + "\n")


def guard():
    if os.path.exists(STOP):
        raise Halt("stop file")
    disk = os.statvfs(BASE)
    if disk.f_bavail * disk.f_frsize < FLOOR:
        raise Halt(f"less than 25 GB free ({disk.f_bavail * disk.f_frsize / 1e9:.1f} GB)")


def mesh(origin, verb, request, work):
    with open(work + "/call.in", "w") as file:
        json.dump(request, file)
    with open(work + "/call.in") as given, open(work + "/call.out", "w") as out, open(work + "/call.err", "w") as err:
        child = subprocess.Popen(["repo", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], cwd=ROOT, stdin=given, stdout=out, stderr=err, start_new_session=True)
        try:
            child.wait(timeout=180)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
            return None, "timeout"
    try:
        with open(work + "/call.out") as file:
            return json.load(file)["result"], ""
    except Exception:
        with open(work + "/call.out") as out, open(work + "/call.err") as err:
            return None, (out.read()[-300:] + " " + err.read()[-300:]).replace("\n", " ")


class Calls:
    def __init__(self, origin, work):
        self.origin, self.work, self.fails, self.made = origin, work, 0, 0
        self.allowed = TOLERANT.get(origin, 8)

    def __call__(self, verb, request):
        guard()
        result, error = mesh(self.origin, verb, request, self.work)
        self.made += 1
        if result is None:
            self.fails += 1
            say(f"{self.origin} {verb} failed ({self.fails} in a row): {error[:400]}")
            if self.fails >= self.allowed:
                raise GiveUp(f"{verb} failed {self.fails} times: {error[:200]}")
            time.sleep(min(60, 10 * self.fails))
        else:
            self.fails = 0
        return result


def head_ms(origin):
    found = [int(name.rsplit("_", 1)[1].split("-")[0]) for name in os.listdir(HEADS) if name.startswith(origin + "_")]
    return max(found, default=0)


def walk(origin, call, state_path):
    state = {"dirs": [""], "files": {}, "errors": 0, "cut": 0}
    if os.path.exists(state_path):
        with open(state_path) as file:
            state = json.load(file)
    dirs, files, width, beat = state["dirs"], state["files"], LIST_DIRS, time.time()
    while dirs:
        chunk = dirs[:width]
        result = call("listing", {"dirs": chunk})
        if result is None:
            width = max(20, len(chunk) // 4)
            continue
        dirs = dirs[len(chunk):]
        answered = set()
        for row in result["rows"]:
            answered.add(row["dir"])
            if row.get("entries") is None:
                state["errors"] += 1
                continue
            for name, kind, size, mtime in row["entries"]:
                path = row["dir"] + "/" + name if row["dir"] else name
                if kind == "d" and name not in SKIP:
                    dirs.append(path)
                elif kind == "f" and name != ".DS_Store":
                    files[path] = (size, mtime)
        rest = [path for path in chunk if path not in answered]
        dirs = rest + dirs
        state["cut"] += len(result.get("truncated") or [])
        if not answered:
            raise GiveUp("listing answered no directory")
        width = min(LIST_DIRS, width * 2)
        state["dirs"] = dirs
        with open(state_path + ".part", "w") as file:
            json.dump(state, file)
        os.replace(state_path + ".part", state_path)
        if time.time() - beat >= 60 or not dirs:
            beat = time.time()
            say(f"{origin} listing: {len(files)} files, {len(dirs)} directories left, {call.made} calls")
    return state


def ignored(paths):
    if not paths:
        return set()
    run = subprocess.run(["git", "-c", "core.quotepath=false", "check-ignore", "--stdin", "-z"], cwd=ROOT, input="".join(path + "\0" for path in paths).encode(), capture_output=True)
    return set(run.stdout.decode(errors="replace").split("\0"))


def compare(files):
    rows = []
    for path, (size, mtime) in files.items():
        try:
            live = os.stat(os.path.join(ROOT, path))
        except OSError:
            rows.append(("missing", path, mtime, size))
            continue
        if live.st_size != size and mtime / 1000 - live.st_mtime > 2:
            rows.append(("newer", path, mtime, size))
    skip = ignored([row[1] for row in rows])
    return [row for row in rows if row[1] not in skip]


def live_sha(path):
    try:
        with open(os.path.join(ROOT, path), "rb") as file:
            return hashlib.sha256(file.read()).hexdigest()
    except OSError:
        return "-"


def copy(origin, call, rows, dest):
    tree, listing = dest + "/tree", dest + "/list.tsv"
    os.makedirs(tree, exist_ok=True)
    if not os.path.exists(listing):
        with open(listing, "w") as file:
            file.write("path\tsha256\tbytes\tmtime_ms\tsha256_live\tclass\tstate\n")
    with open(listing) as file:
        done = {line.split("\t", 1)[0] for line in file.read().splitlines()[1:]}
    kinds = {row[1]: row[0] for row in rows}
    sizes = {row[1]: row[3] for row in rows}
    todo = sorted((row[1] for row in rows if row[1] not in done), key=lambda path: (not path.endswith((".rs", ".ts", ".json", "Cargo.toml")), path))
    saved, refused, bad, width, start, beat = 0, 0, 0, READ_PATHS, time.time(), time.time()
    while todo:
        chunk, weight = [], 0
        for path in todo:
            if len(chunk) >= width or (chunk and weight + sizes[path] > BATCH_BYTES):
                break
            chunk.append(path)
            weight += sizes[path]
        result = call("read", {"paths": chunk})
        if result is None:
            width = max(10, len(chunk) // 2)
            continue
        width = min(READ_PATHS, width * 2)
        out = []
        for row in result["rows"]:
            path = row["path"]
            if path not in sizes:
                continue
            if "base64" not in row:
                out.append((path, "-", sizes[path], "-", live_sha(path), kinds[path], "refused:" + str(row.get("error"))))
                refused += 1
                continue
            data = base64.b64decode(row["base64"])
            target = os.path.join(tree, path)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target + ".part", "wb") as file:
                file.write(data)
            with open(target + ".part", "rb") as file:
                check = hashlib.sha256(file.read()).hexdigest()
            if check != row["sha256"]:
                bad += 1
                os.remove(target + ".part")
                say(f"{origin} checksum failure: {path}")
                out.append((path, "-", sizes[path], "-", live_sha(path), kinds[path], "checksum-failure"))
                continue
            os.replace(target + ".part", target)
            os.utime(target, (row["mtimeMs"] / 1000, row["mtimeMs"] / 1000))
            out.append((path, check, len(data), int(row["mtimeMs"]), live_sha(path), kinds[path], "saved"))
            saved += 1
        if not out:
            raise GiveUp("read answered no path")
        with open(listing, "a") as file:
            for row in out:
                file.write("\t".join(map(str, row)) + "\n")
        got = {row[0] for row in out}
        todo = [path for path in todo if path not in got]
        if time.time() - beat >= 60:
            beat = time.time()
            say(f"{origin} copy: {saved} saved, {len(todo)} left, {bad} checksum failures, {saved / max(beat - start, 1):.1f} files/s")
    with open(listing) as file:
        states = [line.rsplit("\t", 1)[1] for line in file.read().splitlines()[1:]]
    return states.count("saved"), sum(state.startswith("refused") for state in states), states.count("checksum-failure")


def table(row):
    if not os.path.exists(TABLE):
        with open(TABLE, "w") as file:
            file.write("# Machines that publish nothing: what they hold that live does not\n\nWritten by `store-unpublished-save.py`. Newer = later time and another size. Ignored and generated files are left out. \"After its last publication\" is the part that cannot simply be a stale copy of something live since deleted or changed.\n\n| Machine | Last publication | Files listed | Newer | Missing on live | MB | After its last publication (files, MB) | Saved | Refused | Checksum failures | Note |\n|---|---|---|---|---|---|---|---|---|---|---|\n")
    with open(TABLE, "a") as file:
        file.write("| " + " | ".join(map(str, row)) + " |\n")


def machine(origin):
    short = origin.split("-")[1]
    dest = f"{BASE}/{origin}-unpublished"
    work = dest + "/.work"
    os.makedirs(work, exist_ok=True)
    head = head_ms(origin)
    stamp = datetime.datetime.fromtimestamp(head / 1000).strftime("%d.%m %H:%M") if head else "-"
    call = Calls(origin, work)
    listed = newer = missing = megabytes = after = "-"
    saved = refused = bad = "-"
    try:
        say(f"{origin} start: last publication {stamp}")
        state = walk(origin, call, f"{work}/walk.json")
        rows = compare(state["files"])
        with open(f"{LOGS}/{short}-unpublished-rows.json", "w") as file:
            json.dump(rows, file)
        listed = len(state["files"])
        newer = sum(row[0] == "newer" for row in rows)
        missing = len(rows) - newer
        total = sum(row[3] for row in rows)
        megabytes = f"{total / 1e6:.1f}"
        fresh = [row for row in rows if row[2] > head]
        after = f"{len(fresh)}, {sum(row[3] for row in fresh) / 1e6:.1f}"
        note = "; ".join(part for part in (f"{state['errors']} directories refused" if state["errors"] else "", f"{state['cut']} listings cut" if state["cut"] else "") if part)
        say(f"{origin} compared: {listed} files, {newer} newer, {missing} missing, {megabytes} MB, after last publication {after}")
        if total > APPROVAL:
            table((origin, stamp, listed, newer, missing, megabytes, after, "-", "-", "-", "above 2 GB, not copied: needs approval. " + note))
            return
        saved, refused, bad = copy(origin, call, rows, dest)
        say(f"{origin} done: {saved} saved, {refused} refused, {bad} checksum failures")
        table((origin, stamp, listed, newer, missing, megabytes, after, saved, refused, bad, note or "-"))
    except GiveUp as error:
        say(f"{origin} skipped: {error}")
        table((origin, stamp, listed, newer, missing, megabytes, after, saved, refused, bad, f"not finished: {str(error)[:160]}"))


def main():
    say(f"start pid {os.getpid()}: {' '.join(sys.argv[1:])}")
    try:
        for origin in sys.argv[1:]:
            guard()
            machine(origin)
        say("end: all machines handled")
    except Halt as error:
        say(f"halted: {error}")


main()
