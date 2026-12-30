"""📥️ Read only on the cache: follows the index and notes every new entry once with its kind, unshared size, the size and type of its largest blob, storage time and slot, so that what is dropped later can be judged by size and type. Usage, from the checkout root on the hub: python3 -I follow-uploads.py <output.tsv> <end HH:MM> [seconds between looks]"""
import json, os, sys, time

SNAPSHOT = ".cache/b/p/m/fleet/cache-server/v1/.retention/index.snapshot.jsonl"
STORE = os.path.expanduser("~/.cache/semio/cas/v1/o")


def kind_of(path):
    try:
        with open(path, "rb") as handle:
            head = handle.read(20)
    except OSError:
        return "gone"
    if head[:8] == b"!<arch>\n":
        return "archive"
    if head[:4] in (b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe"):
        return {2: "executable", 6: "dylib", 8: "bundle", 1: "object"}.get(int.from_bytes(head[12:16], "little"), "mach-o")
    return "metadata" if head[:4] == b"rust" else "other"


def look(seen, out):
    added = 0
    with open(SNAPSHOT, errors="replace") as handle:
        handle.readline()
        for line in handle:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if not isinstance(row, list) or len(row) < 4 or row[0] in seen:
                continue
            seen.add(row[0])
            kind = (row[3].get("declaration") or {}).get("kind", "none")
            sizes = []
            for digest in set(row[3].get("refs") or []):
                path = f"{STORE}/{digest[:2]}/{digest[2:]}"
                try:
                    sizes.append((os.stat(path).st_size, path))
                except OSError:
                    pass
            large = max(sizes, default=(0, ""))
            out.write("\t".join(map(str, (row[0], kind, sum(size for size, _ in sizes), large[0], kind_of(large[1]) if large[0] >= 1e6 else "small", round(row[3].get("storedAt", 0)), round(row[2])))) + "\n")
            added += 1
    out.flush()
    return added


if __name__ == "__main__":
    end, pause, seen, last = sys.argv[2], float(sys.argv[3]) if len(sys.argv) > 3 else 60, set(), 0
    os.umask(0o077)
    with open(sys.argv[1], "a") as out:
        while time.strftime("%H:%M") < end:
            stamp = os.stat(SNAPSHOT).st_mtime
            if stamp != last:
                last, started = stamp, time.time()
                print(time.strftime("%H:%M:%S"), "new", look(seen, out), "seconds", round(time.time() - started, 1), flush=True)
            time.sleep(pause)
