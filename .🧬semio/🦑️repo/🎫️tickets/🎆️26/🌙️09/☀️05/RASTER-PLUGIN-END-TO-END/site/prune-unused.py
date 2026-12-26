"""✂️ Removes unused demo media from a packed site: `python3 -I prune-unused.py <packed site>`. A file under the two demo folders goes only when no page code (scripts, styles, HTML) names it."""
import os, sys, urllib.parse

SITE = sys.argv[1]
FOLDERS = ("🖼️assets/🖼️images", "🖼️assets/🌱️metabolism")
code = b"".join(open(os.path.join(root, name), "rb").read() for root, _, names in os.walk(SITE) if "/🖼️assets/" not in root + "/" for name in names if name.endswith((".js", ".mjs", ".html", ".css")))
removed = kept = bytes_removed = 0
for folder in FOLDERS:
    for root, _, names in os.walk(os.path.join(SITE, folder), topdown=False):
        for name in names:
            path = os.path.join(root, name)
            if name.encode() in code or urllib.parse.quote(name).encode() in code:
                kept += 1
                continue
            bytes_removed += os.path.getsize(path)
            os.remove(path)
            removed += 1
        if not os.listdir(root):
            os.rmdir(root)
# Design sources (.3dm) carry the paths and names of the machine they were drawn on; the page never reads one it does not name.
for root, _, names in os.walk(os.path.join(SITE, "🖼️assets")):
    for name in names:
        if name.endswith(".3dm") and name.encode() not in code and urllib.parse.quote(name).encode() not in code:
            bytes_removed += os.path.getsize(os.path.join(root, name))
            os.remove(os.path.join(root, name))
            removed += 1
print(f"removed {removed} unused files ({bytes_removed / 1e6:.1f} MB), kept {kept} referenced files")
