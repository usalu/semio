"""🫙️ Keeps a copy of every large module wasm-opt optimizes and records its peak resident size. Usage: python3 -I <this file> <out directory> <seconds>"""
import os, shutil, subprocess, sys, time

out, limit = sys.argv[1], time.time() + float(sys.argv[2])
os.makedirs(out, exist_ok=True)
peaks = {}
while time.time() < limit:
    for line in subprocess.run(["ps", "-axo", "pid=,rss=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines():
        pid, rss, command = line.split(None, 2)
        words = command.split(" ")
        if not words[0].endswith("wasm-opt") or len(words) < 2 or not os.path.isfile(words[1]) or os.path.getsize(words[1]) < 20_000_000:
            continue
        kept = os.path.join(out, f"{pid}-{os.path.basename(words[1])}")
        if not os.path.exists(kept):
            shutil.copyfile(words[1], kept)
            print(time.strftime("%T"), "kept", kept, os.path.getsize(kept), "bytes; flags", " ".join(words[2:]).split(" -o ")[0], flush=True)
        if int(rss) > peaks.get(pid, 0) * 1.2:
            peaks[pid] = int(rss)
            print(time.strftime("%T"), "pid", pid, "resident", int(rss) // 1024, "MB", flush=True)
    time.sleep(3)
