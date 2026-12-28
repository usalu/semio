"""🥄️ Names unpublished files to the replica daemon in small portions through the documented hint directory and waits until each portion has reached the journal, so one publish pass never exceeds the watchdog. Usage: feed-hints.py <paths.txt> [portion]."""
import glob, json, os, sys, time
os.chdir("/Users/ueli/Documents/semio")
portion = int(sys.argv[2]) if len(sys.argv) > 2 else 120
segments = "/Volumes/semio-store/v1/origins/*/segments/*"
wanted = [line for line in open(sys.argv[1], encoding="utf8").read().split("\n") if line and os.path.isfile(line)]
offsets, seen = {}, set()
def scan():
    for name in glob.glob(segments):
        start = offsets.get(name, 0)
        if os.path.getsize(name) <= start: continue
        with open(name, "rb") as data:
            data.seek(start); chunk = data.read()
        end = chunk.rfind(b"\n") + 1; offsets[name] = start + end
        for line in chunk[:end].split(b"\n"):
            if b'"put"' in line:
                try: seen.add(json.loads(line)["path"])
                except (ValueError, KeyError): pass
scan()
left, quiet = [path for path in wanted if path not in seen], 0
print(time.strftime("%T"), "open", len(left), flush=True)
while left and quiet < 4:
    batch = left[:portion]
    name = f".cache/f/hints/{'%d-%d' % (os.getpid(), time.time())}"
    open(os.path.join(os.path.dirname(name), "." + os.path.basename(name)), "w", encoding="utf8").write("\n".join(batch))
    os.rename(os.path.join(os.path.dirname(name), "." + os.path.basename(name)), name + ".hint")
    for _ in range(60):
        time.sleep(10); scan()
        if sum(path in seen for path in batch) >= len(batch) * 0.9: break
    done = sum(path in seen for path in batch); quiet = 0 if done else quiet + 1
    rest = [path for path in batch if path not in seen]
    left = [path for path in left[portion:] if path not in seen] + rest
    print(time.strftime("%T"), "portion", done, "of", len(batch), "open", len(left), flush=True)
print("END open", len(left), left[:5])
