"""🧹️ Removes surely dead folders of <store>/v1/bootstrap/code. DRY RUN unless --really. Not approved: see ../bootstrap-code-2026-12-29.md.

usage: nice -n 19 taskpolicy -b python3 -I remove.py <output folder> [--really --silent-machines-saved --dot-underscore-decided --old-work-decided --every-folder-compared-and-saved]
       ... remove.py <output folder> --restore            puts back everything that still lies aside
Dead: a full 64-hex folder without sealed.json, born AND changed more than 7 days ago, named by no origin record or pin, open in no process of the hub.
It moves a folder to <store>/v1/bootstrap/code-aside first, waits, checks again, and only then deletes, in small steps; it stops on load, on a shrinking disk and on any doubt."""
import json, os, re, stat, subprocess, sys, time

STORE = "/Users/Shared/semio-store/v1"
CODE, ASIDE = STORE + "/bootstrap/code", STORE + "/bootstrap/code-aside"
NEVER = ("e13d499a7060", "48ceffa6a7d8", "8c3af72fb2f5")
LOOK_FIRST = ("a00bffd51cb7", "b7591a9a9977", "e577e60c8a97")
WEEK, WAIT_SECONDS, BATCH, STEP, MAXIMUM_LOAD = 7 * 86400, 1800, 20, 200, 20.0
NEEDED = ("--silent-machines-saved", "--dot-underscore-decided", "--old-work-decided", "--every-folder-compared-and-saved")
word = re.compile(rb"(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])")

def local():
    """🏠️ Whether the store lies on a disk of this machine: over NFS the same removal breaks off half-way."""
    return subprocess.run(["df", "-P", CODE], capture_output=True, text=True).stdout.splitlines()[-1].startswith("/dev/")

if not local(): sys.exit("the store is not on a local disk here: run this on the hub, nothing was done")

def named():
    found = set()
    for origin in os.listdir(STORE + "/origins"):
        base = STORE + "/origins/" + origin
        if origin.startswith(".") or not os.path.isdir(base): continue
        for name in os.listdir(base):
            if name.startswith((".", "collect-owner")) or not name.endswith(".json"): continue
            try: found.update(value.decode() for value in word.findall(open(base + "/" + name, "rb").read(1 << 20)))
            except FileNotFoundError: pass
    found.update(value.decode() for value in word.findall(open(STORE + "/bootstrap/event-pins.json", "rb").read()))
    return found

def opened():
    listed = subprocess.run(["lsof", "-n", "-P", "-F", "n"], capture_output=True).stdout + subprocess.run(["ps", "-Axww", "-o", "command="], capture_output=True).stdout
    if b"\nn/" not in listed: sys.exit("STOP: open files cannot be read")
    return {line.split(b"bootstrap/code/", 1)[1][:64].decode("utf-8", "replace") for line in listed.split(b"\n") if b"bootstrap/code/" in line}

def dead(name, keeps, busy, now):
    path = CODE + "/" + name
    if not re.fullmatch(r"[0-9a-f]{64}", name): return "not a digest"
    if name.startswith(LOOK_FIRST): return "named in newer-code.json: look first"
    try: row = os.lstat(path)
    except FileNotFoundError: return "gone"
    if not stat.S_ISDIR(row.st_mode): return "not a folder"
    if os.path.lexists(path + "/sealed.json"): return "sealed"
    if now - max(row.st_mtime, row.st_birthtime) < WEEK: return "younger than 7 days"
    if name in keeps: return "named"
    if name in busy: return "open"
    if name.startswith(NEVER): sys.exit("STOP: a digest that must never go would be removed: " + name[:12])
    return None

def calm(floor):
    load, room = os.getloadavg()[0], os.statvfs(CODE)
    if load > MAXIMUM_LOAD: sys.exit("STOP: load %.0f above %.0f" % (load, MAXIMUM_LOAD))
    if room.f_bavail * room.f_frsize < floor: sys.exit("STOP: the disk has less free than at the start")

def delete(root, floor):
    done = 0
    for directory, folders, files in os.walk(root, topdown=False):
        for name in files + folders:
            path = directory + "/" + name
            if stat.S_ISDIR(os.lstat(path).st_mode): os.rmdir(path)
            else: os.unlink(path)
            done += 1
            if done % STEP == 0: time.sleep(1); calm(floor)
    os.rmdir(root)

def main():
    out, flags = sys.argv[1], sys.argv[2:]
    log = open(out + "/remove.jsonl", "a")
    say = lambda **row: (log.write(json.dumps({"atMs": int(time.time() * 1000), **row}) + "\n"), log.flush())
    if "--restore" in flags:
        for name in sorted(os.listdir(ASIDE)):
            if not os.path.lexists(CODE + "/" + name): os.rename(ASIDE + "/" + name, CODE + "/" + name); say(name=name, did="restored")
            else: say(name=name, did="kept aside: the name is taken again")
        return
    really = "--really" in flags
    if really and not all(flag in flags for flag in NEEDED): sys.exit("STOP: --really also needs " + " ".join(NEEDED))
    keeps, busy, now = named(), opened(), time.time()
    verdicts = {name: dead(name, keeps, busy, now) for name in sorted(os.listdir(CODE)) if re.fullmatch(r"[0-9a-f]{64}", name)}
    chosen = [name for name, why in verdicts.items() if why is None]
    counts = {}
    for why in verdicts.values(): counts[why or "dead"] = counts.get(why or "dead", 0) + 1
    print(json.dumps(counts))
    if not really:
        for name in chosen: say(name=name, did="would remove")
        print("dry run: %d folders would be moved aside and removed; nothing was changed" % len(chosen))
        return
    room = os.statvfs(CODE); floor = room.f_bavail * room.f_frsize - (1 << 30)
    os.makedirs(ASIDE, exist_ok=True)
    for start in range(0, len(chosen), BATCH):
        calm(floor)
        keeps, busy = named(), opened()
        moved = []
        for name in chosen[start:start + BATCH]:
            why = dead(name, keeps, busy, time.time())
            if why: say(name=name, did="kept", why=why); continue
            os.rename(CODE + "/" + name, ASIDE + "/" + name); moved.append(name); say(name=name, did="aside")
        time.sleep(WAIT_SECONDS)
        keeps, busy = named(), opened()
        for name in moved:
            calm(floor)
            if name in keeps or name in busy:
                if not os.path.lexists(CODE + "/" + name): os.rename(ASIDE + "/" + name, CODE + "/" + name); say(name=name, did="restored: named or open again")
                continue
            delete(ASIDE + "/" + name, floor); say(name=name, did="removed"); time.sleep(2)

if __name__ == "__main__":
    main()
