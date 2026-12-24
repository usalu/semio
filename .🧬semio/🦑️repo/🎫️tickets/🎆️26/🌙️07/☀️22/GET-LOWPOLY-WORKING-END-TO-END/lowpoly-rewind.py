"""⏪️ Puts every framework and stdio source of the frozen copy ~/.lp/src that the live tree changed since CUT back to the newest consistent snapshot on this host (read only), except the folders of frozen-sync.txt. Usage: lowpoly-rewind.py <snapshot folder> <CUT as YYYYmmddHHMM>"""
import os
import shutil
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
LIVE = os.path.realpath(os.path.join(HERE, "../../../../../../.."))
COPY = os.path.expanduser("~/.lp/src")
SNAPSHOT, CUT = sys.argv[1], time.mktime(time.strptime(sys.argv[2], "%Y%m%d%H%M"))
KEPT = tuple(line.strip() + "/" for line in open(os.path.join(HERE, "frozen-sync.txt"), encoding="utf-8") if line.strip())
SKIPPED = {"node_modules", "target", ".git", ".cache", "dist"}

restored, added = 0, []
for root in ("🧰️framework", "✏️s/🔌️plugins/🗄️stdio"):
    for folder, folders, files in os.walk(os.path.join(LIVE, root)):
        folders[:] = [name for name in folders if name not in SKIPPED]
        for name in files:
            relative = os.path.relpath(os.path.join(folder, name), LIVE)
            if relative.startswith(KEPT) or os.lstat(os.path.join(folder, name)).st_mtime <= CUT:
                continue
            source, target = os.path.join(SNAPSHOT, relative), os.path.join(COPY, relative)
            if os.path.isfile(source):
                os.makedirs(os.path.dirname(target), exist_ok=True)
                shutil.copy2(source, target)
                restored += 1
            else:
                added.append(relative)
print(restored, "restored,", len(added), "newer than the snapshot")
for relative in added:
    if relative.endswith((".rs", ".toml")):
        print(relative)
