"""🎞️ Read only: records what lives in the build cache, for a later replay of other orders of removal: every <seconds> it reads the cache's index snapshot and writes one JSON line for each compiled unit that is new, was read again, or is gone, with the bytes of its contents and its compile time (`costMs` of its manifest). Usage, from the checkout root: python3 -I cache-trace.py <file> <until ISO local> <seconds>"""
import json, os, sys, time

CACHE, STORE = ".cache/b/p/m/fleet/cache-server/v1/", os.path.expanduser("~/.cache/semio/cas/v1/o/")
out, until, pause = sys.argv[1], sys.argv[2], float(sys.argv[3])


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
        elif key & 7 == 0:
            yield key >> 3, number()
        else:
            return


def facts(key):
    """The crate, the compile time and the contents (digest and size) of a unit."""
    contents, manifest = [], None
    for number, value in fields(open(CACHE + key, "rb").read()):
        if number == 2:
            digest = dict(fields(dict(fields(value))[2]))
            contents.append((digest[1].decode(), digest.get(2, 0)))
            manifest = manifest or digest[1].decode()
    text = json.load(open(STORE + manifest[:2] + "/" + manifest[2:]))
    return {"crate": text.get("crate"), "costMs": text.get("costMs"), "createdMs": text.get("createdMs"), "contents": contents}


known, last = {}, None
while time.strftime("%Y-%m-%dT%H:%M") < until:
    try:
        stamp = os.path.getmtime(CACHE + ".retention/index.snapshot.jsonl")
        if stamp != last:
            last, now, rows = stamp, int(stamp * 1000), {}
            for line in open(CACHE + ".retention/index.snapshot.jsonl"):
                row = json.loads(line)
                if isinstance(row, list) and len(row) > 3 and row[3] and (row[3].get("declaration") or {}).get("kind") == "rust-unit":
                    rows[row[0]] = (row[2], row[3]["storedAt"])
            with open(out, "a") as trace:
                say = lambda **row: trace.write(json.dumps(row) + "\n")
                say(kind="snapshot", atMs=now, units=len(rows))
                for key, (accessed, stored) in rows.items():
                    if key not in known or known[key][1] != stored:
                        try:
                            say(kind="unit", atMs=now, key=key[-64:], storedMs=stored, accessedMs=accessed, **facts(key))
                        except (OSError, ValueError, KeyError, IndexError, TypeError):
                            say(kind="unit", atMs=now, key=key[-64:], storedMs=stored, accessedMs=accessed)
                    elif known[key][0] != accessed:
                        say(kind="read", atMs=now, key=key[-64:], accessedMs=accessed)
                for key in known.keys() - rows.keys():
                    say(kind="gone", atMs=now, key=key[-64:])
            known = rows
    except (OSError, ValueError):
        pass
    time.sleep(pause)
