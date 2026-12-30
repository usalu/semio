"""🧮 Read only: which jobs ran on which worker, with argv and exit code: `record <file> <until HH:MM> <workers>` samples the scheduler's operations every 2 s and the workers' agent logs every 150 s into JSON lines; `count <file> <from HH:MM:SS> <to HH:MM:SS>` prints the numbers per worker and the holes of the logs."""
import collections, json, os, re, subprocess, sys, time
os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"

OPERATIONS, STORE = ".cache/f/sidecars/build-scheduler.operations.json", os.path.expanduser("~/.cache/semio/cas/v1/o/")
utc = lambda text: time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(time.mktime(time.strptime(time.strftime("%Y-%m-%d ") + text, "%Y-%m-%d %H:%M:%S"))))


def fields(data):
    at = 0

    def number():
        nonlocal at
        shift = value = 0
        while True:
            byte = data[at]
            at += 1
            value |= (byte & 127) << shift
            shift += 7
            if byte < 128:
                return value

    while at < len(data):
        key = number()
        if key & 7 == 2:
            size = number()
            yield key >> 3, data[at:at + size]
            at += size
        else:
            yield key >> 3, number()


def blob(digest):
    return open(STORE + digest[:2] + "/" + digest[2:], "rb").read()


def arguments(action):
    try:
        command = dict(fields(dict(fields(blob(action)))[1]))[1].decode()
        return [value.decode(errors="replace") for key, value in fields(blob(command)) if key == 1]
    except (OSError, KeyError, IndexError, ValueError):
        return None


def started(line):
    """🔎 The argv of a started job from the first digits of its action that the agent logs."""
    match = re.search(r"worker started: (\S+) ([0-9a-f]{12})", line)
    if not match:
        return {}
    try:
        full = [match[2][:2] + name for name in os.listdir(STORE + match[2][:2]) if name.startswith(match[2][2:])]
    except OSError:
        full = []
    return {"id": match[1], "argv": arguments(full[0]) if len(full) == 1 else None}


def record(path, until, workers):
    seen, lines, calls, asked = set(), set(), {}, 0
    with open(path, "a") as out:
        def put(**row):
            out.write(json.dumps(row, ensure_ascii=False) + "\n")
            out.flush()

        while time.strftime("%H:%M") < until:
            try:
                rows = json.load(open(OPERATIONS))["operations"]
            except (OSError, ValueError):
                rows = []
            for row in rows:
                key = (row["id"], row["attempt"], (row.get("worker") or {}).get("origin"))
                if key[2] in workers and key not in seen:
                    seen.add(key)
                    put(kind="job", at=time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime()), id=f"{key[0]}.{key[1]}", worker=key[2], requester=row.get("requester"), action=row["action"]["hash"], argv=arguments(row["action"]["hash"]))
            if not calls and time.time() - asked > 150:
                asked = time.time()
                calls = {name: subprocess.Popen(["repo", "fleet", "mesh", "call", name, "log", "--json", "--language=en"], stdout=open(f"{path}.{name}", "w"), stderr=subprocess.DEVNULL) for name in workers}
            for name, call in list(calls.items()):
                if call.poll() is None:
                    if time.time() - asked > 90:
                        call.kill()
                    continue
                del calls[name]
                try:
                    files = json.loads(next(line for line in open(f"{path}.{name}") if line.startswith("{")))["result"]["files"]
                    tail = [line for file in files if "build-agent" in (file.get("name") or file.get("path")) for line in file.get("tail") or []]
                except (StopIteration, ValueError, KeyError):
                    put(kind="silent", worker=name, at=time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime()))
                    continue
                stamps = [line[:19] for line in tail if line[:2] == "20"]
                put(kind="span", worker=name, first=stamps[0] if stamps else None, last=stamps[-1] if stamps else None)
                for line in tail:
                    if (name, line) not in lines and re.search(r"worker (started|finished|refused)|not-verified", line):
                        lines.add((name, line))
                        put(kind="line", worker=name, line=line[:400], **started(line))
            time.sleep(2)


def count(path, start, end):
    rows, start, end = [json.loads(line) for line in open(path)], utc(start), utc(end)
    known = {}
    for row in rows:
        if row.get("argv") or row["kind"] == "job" and row["id"] not in known:
            known[row["id"]] = {"at": "", **known.get(row["id"], {}), **row}
    for name in sorted({row["worker"] for row in rows}):
        begun, ended, refused, unverified = {}, {}, 0, 0
        for row in rows:
            if row["kind"] != "line" or row["worker"] != name or not (start <= row["line"][:19] < end or "not-verified" in row["line"]):
                continue
            unverified += "not-verified" in row["line"]
            refused += "worker refused" in row["line"]
            if match := re.search(r"worker started: (\S+)", row["line"]):
                begun[match[1]] = row["line"][:19]
            if match := re.search(r"worker finished: (\S+) (.*)", row["line"]):
                ended[match[1]] = match[2]
        for key, row in known.items():
            if row["worker"] == name and start <= row["at"] < end:
                begun.setdefault(key, row["at"])
        what = lambda key: "unknown" if not (known.get(key) or {}).get("argv") else known[key]["argv"][0] if known[key]["argv"][0].startswith("@tool:") else "operation"
        spans = sorted({(row["first"], row["last"]) for row in rows if row["kind"] == "span" and row["worker"] == name and row["first"]})
        reach, holes = start, []
        for first, last in spans:
            if first > reach:
                holes.append((reach[11:], min(first, end)[11:]))
            reach = max(reach, last)
        tests = [key for key in begun if what(key) == "operation"]
        print(name, "| started", len(begun), dict(collections.Counter(map(what, begun))), "| operation ends", dict(collections.Counter(ended.get(key, "end not seen") for key in tests)), "| refused", refused, "| not-verified lines", unverified, "| log holes (UTC)", holes)


if __name__ == "__main__":
    if sys.argv[1] == "record":
        record(sys.argv[2], sys.argv[3], sys.argv[4:])
    else:
        count(*sys.argv[2:5])
