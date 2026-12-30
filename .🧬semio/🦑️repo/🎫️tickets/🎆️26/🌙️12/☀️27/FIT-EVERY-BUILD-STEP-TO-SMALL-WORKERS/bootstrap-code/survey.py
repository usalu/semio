"""🔎️ Reads <store>/v1/bootstrap/code and writes only below the given output folder: `names` lists the top level with kinds and times, `sizes <count>` walks a sample spread over kinds and ages and records what each folder holds and what deleting it alone would free (APFS private size). Reads only; a pause after every folder; a rerun goes on where it stopped.
usage: nice -n 19 taskpolicy -b python3 -I survey.py <names|sizes> <output folder> [count]"""
import ctypes, json, os, re, stat, struct, sys, time

CODE = "/Users/Shared/semio-store/v1/bootstrap/code"
libc = ctypes.CDLL("/usr/lib/libSystem.B.dylib", use_errno=True)
class Attributes(ctypes.Structure): _fields_ = [("count", ctypes.c_ushort), ("reserved", ctypes.c_uint16), ("common", ctypes.c_uint32), ("volume", ctypes.c_uint32), ("directory", ctypes.c_uint32), ("file", ctypes.c_uint32), ("fork", ctypes.c_uint32)]
wanted, buffer = Attributes(5, 0, 0, 0, 0, 0, 0x8), ctypes.create_string_buffer(32)

def private(path):
    if libc.getattrlist(os.fsencode(path), ctypes.byref(wanted), buffer, 32, ctypes.c_ulong(0x21)): return None
    return struct.unpack_from("<q", buffer.raw, 4)[0]

def kind(name, sealed, directory):
    if name.startswith("._"): return "appledouble"
    if name.startswith(".tmp-"): return "temporary"
    if name.startswith("."): return "dot"
    if re.fullmatch(r"[0-9a-f]{64}", name): return "sealed" if sealed else "unsealed"
    return "other"

def age(row, now):
    hours = (now - row["mtime"]) / 3600
    return "today" if hours < 24 else "under7" if hours < 168 else "7to30" if hours < 720 else "older"

def names(out):
    with open(out + "/names.jsonl", "w") as result, os.scandir(CODE) as entries:
        for index, entry in enumerate(entries):
            row = entry.stat(follow_symlinks=False)
            directory = stat.S_ISDIR(row.st_mode)
            sealed = directory and os.path.lexists(entry.path + "/sealed.json")
            result.write(json.dumps({"name": entry.name, "kind": kind(entry.name, sealed, directory), "directory": directory, "mtime": row.st_mtime, "birth": row.st_birthtime, "size": row.st_size, "seal": sealed}) + "\n")
            if index % 100 == 99: result.flush(); time.sleep(0.2)

def walk(root):
    files = bytes_held = own = links = companions = 0
    newest = 0.0
    pending = [root]
    while pending:
        path = pending.pop()
        row = os.lstat(path)
        newest = max(newest, row.st_mtime)
        if stat.S_ISDIR(row.st_mode):
            with os.scandir(path) as entries: pending.extend(entry.path for entry in entries)
            continue
        files += 1
        companions += os.path.basename(path).startswith("._")
        bytes_held += row.st_blocks * 512
        if row.st_nlink > 1: links += 1
        elif stat.S_ISREG(row.st_mode):
            share = private(path)
            own += row.st_blocks * 512 if share is None else share
    top = sorted(os.listdir(root))
    return {"top": top, "appledouble": companions, "files": files, "allocated": bytes_held, "private": own, "linked": links, "newest": newest}

def sizes(out, count):
    now = time.time()
    rows = [json.loads(line) for line in open(out + "/names.jsonl")]
    done = {json.loads(line)["name"] for line in open(out + "/sizes.jsonl")} if os.path.exists(out + "/sizes.jsonl") else set()
    groups = {}
    for row in rows:
        if row["directory"]: groups.setdefault((row["kind"], age(row, now)), []).append(row)
    total = sum(len(group) for group in groups.values())
    chosen = []
    for key, group in sorted(groups.items(), key=lambda item: (item[0][0] != "unsealed", item[0])):
        group.sort(key=lambda row: (row["mtime"], row["name"]))
        share = min(len(group), max(4 if key[0] == "unsealed" else 1, round(count * len(group) / total)))
        chosen += [(key, group[int((index + 0.5) * len(group) / share)]) for index in range(share)]
    with open(out + "/sizes.jsonl", "a") as result:
        for key, row in chosen:
            if row["name"] in done: continue
            started = time.time()
            try: found = walk(CODE + "/" + row["name"])
            except OSError as error: found = {"error": error.errno}
            result.write(json.dumps({"name": row["name"], "kind": key[0], "age": key[1], "seconds": round(time.time() - started, 2), **found}) + "\n")
            result.flush()
            time.sleep(1.5)

if __name__ == "__main__":
    if sys.argv[1] == "names": names(sys.argv[2])
    else: sizes(sys.argv[2], int(sys.argv[3]))
