"""⏮️ Puts files of the plugin framework back to their git version in the build copy: they carried half of the live-edit change of the Nest plugin (three type parameters, provisional revisions) without its other half. Read-only for git and live. Usage (repo root): python3 -I <this file> <copy>"""
import os, subprocess, sys

copy, plugin = os.path.abspath(sys.argv[1]), "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
names = ("⏯️tool-run/🧵️instance/📥️staging/🧺️bundle", "🪜️maintenance-ladder/📥️staging/🧺️bundle", "🧵️instance/📥️staging/🏗️ctx-builders", "🧵️instance/🏁️close-maintenance/🧺️bundle", "🧵️instance/🧩️extensions", "🧵️instance/👷️jobs/📥️staging/⏯️tool-run")
listing = subprocess.run(["git", "ls-tree", "-r", "-z", "HEAD", "--", plugin], stdout=subprocess.PIPE, check=True).stdout.decode().split("\0")
blobs = {row.split("\t")[1]: row.split()[2] for row in listing if row}
for name in names:
    path = f"{plugin}/{name}/🦀️.rs"
    target = os.path.join(copy, path)
    data = subprocess.run(["git", "cat-file", "blob", blobs[path]], stdout=subprocess.PIPE, check=True).stdout
    if open(target, "rb").read() != data:
        os.remove(target)
        open(target, "wb").write(data)
        print("git version", name)
import hashlib
for path, blob in sorted(blobs.items()):
    target = os.path.join(copy, path)
    if path.endswith(".rs") and "🧪️test" not in path and os.path.isfile(target):
        data = open(target, "rb").read()
        if hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest() != blob:
            print("differs", path[len(plugin) + 1:])
