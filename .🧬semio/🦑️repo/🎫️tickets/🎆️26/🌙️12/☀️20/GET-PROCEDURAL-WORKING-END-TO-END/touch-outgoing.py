"""👆️ Gives every outgoing file of a list a new modification time, content unchanged, so the replica's watcher publishes it at once instead of after its walk over the whole tree. Usage: touch-outgoing.py <root> <list> code|ticket"""
import os, sys, time

root, listing, kind = sys.argv[1:4]
paths = [line.rstrip("\n") for line in open(listing, encoding="utf8")]
chosen = [p for p in paths if (p.startswith(".🧬semio/") == (kind == "ticket")) and os.path.isfile(os.path.join(root, p))]
for at, path in enumerate(chosen):
    os.utime(os.path.join(root, path))
    if at % 200 == 199:
        time.sleep(1)
print(time.strftime("%H:%M:%S"), kind, len(chosen), "touched", flush=True)
