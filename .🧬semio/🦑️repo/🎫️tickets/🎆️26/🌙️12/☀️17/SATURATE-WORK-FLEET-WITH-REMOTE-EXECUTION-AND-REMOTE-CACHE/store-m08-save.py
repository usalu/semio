"""Copies the files g1-m08 holds newer than the hub, or alone, over the read-only mesh verb `read`; resumable, one call at a time.

Usage: nice python3 store-m08-save.py   (stop: create the STOP file in the destination)"""
import base64, datetime, hashlib, json, os, signal, subprocess, time

ROOT = "/Users/ueli/Documents/semio"
HERE = os.path.dirname(os.path.abspath(__file__))
LOGS = HERE + "/🗑️generated/day-1226/store"
DEST = os.path.expanduser("~/.local/share/semio/lost-all-2026-12-26/g1-m08-unpublished")
TREE, LIST, STOP, WORK = DEST + "/tree", DEST + "/list.tsv", DEST + "/STOP", DEST + "/.work"
ORIGIN = "g1-m08"
GENERATED = {"dist", "target", "🤖️generated"}
FLOOR = 25 * 1000 ** 3
BATCH_BYTES = 3_000_000


def say(text):
    with open(LOGS + "/m08-save.log", "a") as log:
        log.write(time.strftime("%d %H:%M:%S ") + text + "\n")


def live_sha(path):
    try:
        with open(os.path.join(ROOT, path), "rb") as file:
            return hashlib.sha256(file.read()).hexdigest()
    except OSError:
        return "-"


def read(paths):
    with open(WORK + "/call.in", "w") as file:
        json.dump({"paths": paths}, file)
    with open(WORK + "/call.in") as given, open(WORK + "/call.out", "w") as out, open(WORK + "/call.err", "w") as err:
        child = subprocess.Popen(["repo", "fleet", "mesh", "call", ORIGIN, "read", "--input=-", "--json"], cwd=ROOT, stdin=given, stdout=out, stderr=err, start_new_session=True)
        try:
            child.wait(timeout=150)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
            return None, "timeout"
    try:
        with open(WORK + "/call.out") as file:
            return json.load(file)["result"], ""
    except Exception:
        with open(WORK + "/call.out") as out, open(WORK + "/call.err") as err:
            return None, (out.read()[-200:] + err.read()[-300:]).replace("\n", " ")


def record(rows):
    with open(LIST, "a") as file:
        for row in rows:
            file.write("\t".join(map(str, row)) + "\n")


def order(row):
    path = row[1]
    source = path.endswith((".rs", ".ts", ".json")) or path.endswith("/Cargo.toml")
    first = source and (path.startswith("✏️s/🔌️plugins/📕️norm/") or path.startswith("🧰️framework/🔨️modules/"))
    return (0 if first else 1, path)


def main():
    os.makedirs(TREE, exist_ok=True)
    os.makedirs(WORK, exist_ok=True)
    with open(LOGS + "/m08-rows.json") as file:
        rows = [row for row in json.load(file) if row[0] in ("newer", "missing")]
    sizes = {row[1]: row[4] for row in rows}
    kinds = {row[1]: row[0] for row in rows}
    if not os.path.exists(LIST):
        record([("path", "sha256", "bytes", "mtime_m08_ms", "sha256_live", "class", "state")])
    with open(LIST) as file:
        done = {line.split("\t", 1)[0] for line in file.read().splitlines()[1:]}
    listed = [row for row in rows if set(row[1].split("/")) & GENERATED and row[1] not in done]
    record([(row[1], "-", row[4], int(row[2]), live_sha(row[1]), row[0], "listed-only") for row in listed])
    done |= {row[1] for row in listed}
    todo = [row[1] for row in sorted(rows, key=order) if row[1] not in done]
    total, count, saved, bytes_in, bad, fails, calls = len(rows), len(done), 0, 0, 0, 0, 0
    say(f"start pid {os.getpid()}: {total} rows, {count} recorded, {len(todo)} to copy")
    trials, rates, batch, start, beat = [50, 100, 200], {}, 50, time.time(), 0.0
    while todo:
        if os.path.exists(STOP):
            say("stopped by the stop file")
            break
        disk = os.statvfs(DEST)
        if disk.f_bavail * disk.f_frsize < FLOOR:
            say(f"stopped: less than 25 GB free ({disk.f_bavail * disk.f_frsize / 1e9:.1f} GB)")
            break
        wanted = trials[0] if trials else batch
        chunk, weight = [], 0
        for path in todo:
            if len(chunk) >= wanted or (chunk and weight + sizes[path] > BATCH_BYTES):
                break
            chunk.append(path)
            weight += sizes[path]
        began = time.time()
        result, error = read(chunk)
        took = time.time() - began
        calls += 1
        if result is None:
            fails += 1
            say(f"call failed ({fails} in a row, {len(chunk)} paths, {took:.0f} s): {error[:300]}")
            batch = max(10, batch // 2)
            trials = trials[1:] if fails > 2 else trials
            if fails >= 20:
                say("stopped: 20 calls in a row failed")
                break
            time.sleep(min(120, 10 * fails))
            continue
        fails = 0
        out = []
        for row in result["rows"]:
            path = row["path"]
            if path not in sizes:
                continue
            if "base64" not in row:
                out.append((path, "-", sizes[path], "-", live_sha(path), kinds[path], "refused:" + str(row.get("error"))))
                continue
            data = base64.b64decode(row["base64"])
            target = os.path.join(TREE, path)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target + ".part", "wb") as file:
                file.write(data)
            with open(target + ".part", "rb") as file:
                check = hashlib.sha256(file.read()).hexdigest()
            if check != row["sha256"]:
                bad += 1
                os.remove(target + ".part")
                say("checksum failure: " + path)
                continue
            os.replace(target + ".part", target)
            os.utime(target, (row["mtimeMs"] / 1000, row["mtimeMs"] / 1000))
            out.append((path, check, len(data), int(row["mtimeMs"]), live_sha(path), kinds[path], "saved"))
            saved += 1
            bytes_in += len(data)
        record(out)
        got = {row[0] for row in out}
        count += len(got)
        todo = [path for path in todo if path not in got]
        rest = result.get("rest") or []
        if not got:
            say(f"no progress: {len(chunk)} asked, rest {str(rest)[:200]}")
            todo = todo[len(chunk):] + todo[:len(chunk)]
            fails += 1
        if trials:
            size = trials.pop(0)
            rates[size] = len(got) / max(took, 0.1)
            say(f"measure: {size} paths asked, {len(chunk)} sent, {len(got)} answered, {took:.1f} s, {weight / 1e3:.0f} kB, {rates[size]:.2f} files/s")
            if not trials:
                batch = max(rates, key=rates.get)
                say(f"measure: batch size {batch}")
        elif batch < max(rates, key=rates.get, default=50):
            batch = min(batch * 2, max(rates, key=rates.get))
        if time.time() - beat >= 60:
            beat = time.time()
            rate = saved / max(beat - start, 1)
            left = len(todo) / rate if rate else 0
            end = (datetime.datetime.now() + datetime.timedelta(seconds=left)).strftime("%d %H:%M")
            say(f"progress: {count}/{total} recorded, {saved} saved now, {bytes_in / 1e6:.1f} MB, {calls} calls, {bad} checksum failures, {rate:.2f} files/s, ETA {end}")
    say(f"end: {count}/{total} recorded, {saved} saved in this run, {bytes_in / 1e6:.1f} MB, {bad} checksum failures, {len(todo)} left")


main()
