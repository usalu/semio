"""📈️ Resident memory of the running gateway binary, sampled every 20 ms until it ends: python3 -I rss.py <binary name> <out>"""
import subprocess
import sys
import time

start, seen = time.time(), False
with open(sys.argv[2], "w") as out:
    while time.time() - start < 150:
        listing = subprocess.run(["ps", "-axo", "rss=,command="], capture_output=True, text=True, errors="replace").stdout
        rows = [row.split(None, 1) for row in listing.splitlines()]
        sizes = [int(row[0]) for row in rows if len(row) == 2 and row[1].split(" ")[0].endswith("/" + sys.argv[1])]
        if sizes:
            seen = True
            out.write(f"{time.time():.2f} {sizes[0] // 1024}\n")
            out.flush()
        elif seen:
            break
        time.sleep(0.02)
