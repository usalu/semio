"""🎯️ Sends one carried Cargo request to the fleet while a Cargo worker serves and shows room, until one runs it.

python3 fleet-try.py <log> <minutes> <repo arguments after the worker choice …>
python3 fleet-try.py --await <minutes> only waits until one of the workers serves and has room.
`--on any` asks the ranked workers in turn and then leaves the request in the queue; FLEET_WORKERS="g1-m16 …" allows only these, after a refusal the next one that serves and has room; one that withholds Cargo is asked as soon as its ready record withholds it no longer, one with a stage hold after two minutes, one that refused after accepting at once.
No two senders of this Mac have a request at the same worker (locks under fleet/locks).
FLEET_AFTER=<log> gives the request of that log the first claim: a worker is asked only when it has just refused that request, when that request is held up at another worker, or when it runs.
A run whose result is lost on the way back is asked for again.
FLEET_DROPS=<n> leaves a worker out for 20 minutes after it accepted and dropped out n times.
A folder is sent once; later requests name its digest, and the folder again when the store has dropped its packs.
"""
import fcntl, json, os, re, subprocess, sys, time

ORIGINS = "/Volumes/semio-store/v1/origins"
WORKERS = [f"g1-m{number:02}" for number in (2, 7, 11, 13, 15, 16, 17, 18, 20, 21, 22)]
NAMED = os.environ.get("FLEET_WORKERS", "").split()
FLOOR, REQUEST = 3276, int(os.environ.get("FLEET_NEED", "1300"))
LOCKS = os.path.dirname(os.path.abspath(__file__)) + "/🗑️generated/fleet/locks"
RAN = r"running on g1-|ended with status \d"
REFUSED = ["no worker could take the operation", "lacks or changed the blob", "was sent from this machine", "no ready checkout candidate", "no worker had room", "Cannot find module"]
if sys.argv[1:2] == ["--await"]:
    LIMIT = time.time() + float(sys.argv[2]) * 60
log, minutes, rest = sys.argv[1], float(sys.argv[2]), sys.argv[3:]


def record(worker, name):
    try:
        with open(f"{ORIGINS}/{worker}/{name}.json") as source:
            return json.load(source)
    except (OSError, ValueError):
        return {}


def available(worker):
    return (record(worker, "memory").get("host") or {}).get("availableMegabytes")


def ready(worker):
    serving = record(worker, "serving")
    fresh = time.time() * 1000 - serving.get("updatedMs", 0) < 90_000
    room = available(worker)
    if "cargo" in ((record(worker, "ready").get("degraded") or {}).get("capabilitiesWithheld") or []):
        return False
    return fresh and (serving.get("verdict") or {}).get("serves") is True and (room is None or room >= FLOOR + REQUEST)


def alone(worker):
    os.makedirs(LOCKS, exist_ok=True)
    lock = open(f"{LOCKS}/{worker}", "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return lock
    except OSError:
        lock.close()
        return None


def behind(worker):
    ahead = os.environ.get("FLEET_AFTER")
    if not ahead:
        return True
    try:
        text, age = open(ahead, encoding="utf8", errors="replace").read(), time.time() - os.path.getmtime(ahead)
    except OSError:
        return False
    asked = re.findall(r"(?m)^== (\d\d):(\d\d):(\d\d) (\S+)$", text)
    if age > 240 or re.search(r"\] cargo carried: running on g1-", text):
        return True
    now = time.localtime()
    since = [((now.tm_hour * 3600 + now.tm_min * 60 + now.tm_sec - int(h) * 3600 - int(m) * 60 - int(c)) % 86400, name) for h, m, c, name in asked]
    busy = bool(since) and since[-1][1] != worker and since[-1][0] > 25
    return busy or any(name == worker and seconds < 150 for seconds, name in since[:-1])


def words(source):
    return [f"--source={source}" if word.startswith("--source=") else word for word in rest]


def wait():
    while time.time() < LIMIT:
        if any(map(ready, NAMED or WORKERS)):
            return 0
        time.sleep(5)
    return 75


def main():
    folder = source = next(word[9:] for word in rest if word.startswith("--source="))
    end, asked = time.time() + minutes * 60, 0
    unknown, turned, later, dropped = 0, {}, {}, {}
    while time.time() < end:
        lock, target = None, None if NAMED else "any" if any(map(ready, WORKERS)) else None
        for name in sorted((name for name in NAMED if later.get(name, 0) < time.time() and ready(name) and behind(name)), key=lambda name: turned.get(name, 0)):
            lock = alone(name)
            if lock:
                target = name
                break
        if target:
            asked += 1
            with open(log, "a+") as output:
                output.write(f"== {time.strftime('%T')} {target}\n")
                output.flush()
                start = output.tell()
                code = subprocess.call(["repo", "fleet", "run", "--on", target, "--platform=darwin-arm64", "--language=en", *words(source)], stdout=output, stderr=subprocess.STDOUT)
                output.seek(start)
                text = output.read()
            if lock:
                lock.close()
            unknown = 0 if any(part in text for part in REFUSED) else unknown + 1
            lost = code != 0 and "downloading the result" in text and "The operation timed out" in text
            if not lost and re.search(RAN, text) or code == 0 or unknown == 3:
                print(f"ended with {code} after {asked} requests")
                return code
            if os.environ.get("FLEET_DROPS") and re.search(r"(?m)^cargo carried accepted by", text) and "declined (" in text:
                dropped[target] = dropped.get(target, 0) + 1
                if dropped[target] >= int(os.environ["FLEET_DROPS"]):
                    dropped[target], later[target] = 0, time.time() + 1200
                    continue
            if "refused after accepting" in text:
                time.sleep(3)
                continue
            turned[target] = turned.get(target, 0) + 1
            if re.search(r"candidate for \S+ (cargo|stage-held|setup record|working)", text):
                later[target] = time.time() + (15 if re.search(r"candidate for \S+ cargo", text) else 120)
            sent = re.search(r"--source=([0-9a-f]{64})", text)
            source = sent.group(1) if sent else source
            if "lacks or changed the blob" in text or "was sent from this machine" in text:
                source = folder
        time.sleep(float(os.environ.get("FLEET_PAUSE", "20")))
    print(f"no worker started it, {asked} requests")
    return 75


sys.exit(wait() if log == "--await" else main())
