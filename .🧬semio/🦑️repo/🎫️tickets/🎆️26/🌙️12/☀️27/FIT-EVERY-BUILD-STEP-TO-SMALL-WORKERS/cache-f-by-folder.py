"""🗂️ The folders of .cache/f by size, with how well their files would pack and whether the storage ledger or the disk recovery names them. Reads only: cache-f-by-folder.py [seconds per folder]"""
import json, os, sys, time, zlib
root = os.path.expanduser("~/Documents/semio"); base = root + "/.cache/f"; limit = float(sys.argv[1]) if len(sys.argv) > 1 else 12
lib = root + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
ledger = open(lib + "⚡️caching/💾️storage/🧾️ledger/🔣️policy.json", encoding="utf8").read(); recovery = open(lib + "🏗️build/🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json", encoding="utf8").read()
rows = []
for entry in os.scandir(base):
    start = time.time(); n = size = 0; newest = oldest = None; biggest = []; whole = True
    if entry.is_dir(follow_symlinks=False):
        for a, d, f in os.walk(entry.path):
            for x in f:
                try: s = os.lstat(a + "/" + x)
                except OSError: continue
                n += 1; size += s.st_blocks * 512; newest = max(newest or 0, s.st_mtime); oldest = min(oldest or 9e18, s.st_mtime)
                if s.st_size > 20000: biggest.append((s.st_size, a + "/" + x)); biggest = sorted(biggest, reverse=True)[:12] if len(biggest) > 40 else biggest
            if time.time() - start > limit: whole = False; break
    else:
        s = entry.stat(follow_symlinks=False); n, size, newest, oldest = 1, s.st_blocks * 512, s.st_mtime, s.st_mtime; biggest = [(s.st_size, entry.path)]
    if size < 20 * 2**20: continue
    raw = packed = 0
    for z, p in sorted(biggest, reverse=True)[:3]:
        try: b = open(p, "rb").read(4 * 2**20)
        except OSError: continue
        raw += len(b); packed += len(zlib.compress(b, 1))
    rows.append((size, entry.name, n, whole, (time.time() - (oldest or time.time())) / 86400, round(100 * packed / raw) if raw else None, f'"f/{entry.name}"' in ledger, f".cache/f/{entry.name}" in recovery))
for size, name, n, whole, age, pack, inledger, inrecovery in sorted(rows, reverse=True):
    print(f"{size / 2**20:8.0f} MiB{'' if whole else '+'} {n:7} files  oldest {age:5.1f} d  packs to {pack} %  ledger {'yes' if inledger else 'NO'}  recovery {'yes' if inrecovery else 'NO'}  {name}")
