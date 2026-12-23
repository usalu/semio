"""🛟️ Backs up the remodel sources and every restored file each ten minutes and restores files the sync deleted and ends as soon as it replaces one with an older version; newer versions from other machines are only printed. Usage: python3 guard-remodel-sources.py <backup dir> <list.json> (repo root)"""
import glob
import json
import os
import shutil
import subprocess
import sys
import time

backup, listing = sys.argv[1:3]
ours = "✏️s/🔌️plugins/📸️remodel"
listed = set(json.load(open(listing)))
started = time.time()
copied = 0
seen = set()
while True:
    hits = []
    for record in glob.glob(".cache/f/lost/*/.lost.json"):
        if record in seen or os.path.getctime(record) <= started:
            continue
        seen.add(record)
        entry = json.load(open(record))
        path, kept = entry["path"], os.path.dirname(record)
        if not (path.startswith(ours) or path in listed):
            continue
        copies = [os.path.join(kept, name) for name in os.listdir(kept) if not name.endswith(".lost.json")]
        if not os.path.exists(path) and copies:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            shutil.copyfile(copies[0], path)
            print(time.strftime("%H:%M"), "deleted by the sync, restored", path, flush=True)
            continue
        if copies and os.path.exists(path) and open(copies[0], "rb").read() == open(path, "rb").read():
            continue
        edited = max((os.path.getmtime(os.path.join(kept, name)) for name in os.listdir(kept) if not name.endswith(".lost.json")), default=time.time())
        if int(entry["hlc"].split("-")[0]) / 1000 < edited:
            hits.append((path, kept))
        else:
            print("newer version from", entry["origin"], kept, path, flush=True)
    if hits:
        print(f"the sync replaced {len(hits)} of our files with older versions:")
        for path, kept in hits[:80]:
            print(kept, path)
        sys.exit(0)
    if time.time() - copied > 600:
        copied = time.time()
        target = os.path.join(backup, time.strftime("%H%M"))
        os.makedirs(target, exist_ok=True)
        files = subprocess.run(["find", ours, "-type", "f", "-not", "-path", "*/node_modules/*", "-not", "-path", "*/🗑️generated/*"], capture_output=True, text=True).stdout.splitlines()
        for path in [*files, *listed]:
            if os.path.isfile(path):
                os.makedirs(os.path.join(target, os.path.dirname(path)), exist_ok=True)
                subprocess.run(["cp", "-c", path, os.path.join(target, path)], check=False)
        for old in sorted(os.listdir(backup), key=lambda name: os.path.getmtime(os.path.join(backup, name)))[:-12]:
            shutil.rmtree(os.path.join(backup, old))
    time.sleep(20)
