#!/usr/bin/env python3
"""H294: restages H99 on live as a landing stage. Usage: build-stage-a.py <stage dir>. Copies the live bases, applies H99 landing.patch to the tree copies, adds the new probe and limits files."""
import hashlib, json, os, shutil, subprocess, sys
R = "/Users/ueli/Documents/semio"
T = R + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
H = T + "/🧰️scripts/H99"
LIB = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
BS = LIB + "/⚡️caching/🦀️cargo/🗃️unit-cache/🏗️buildscript"
CAP = "🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🧮️units"
out = sys.argv[1]
shutil.rmtree(out, ignore_errors=True)
os.makedirs(out + "/base"); os.makedirs(out + "/tree")
patch = open(H + "/landing.patch", encoding="utf-8").read()
files = [l[4:].split("\t")[0] for l in patch.splitlines() if l.startswith("+++ ")]
bases = {}
for f in files:
    rel = LIB + "/" + f
    data = open(R + "/" + rel, "rb").read()
    h = hashlib.sha256(data).hexdigest(); bases[rel] = h
    open(out + "/base/" + h, "wb").write(data)
    os.makedirs(os.path.dirname(out + "/tree/" + rel), exist_ok=True)
    shutil.copyfile(R + "/" + rel, out + "/tree/" + rel)
r = subprocess.run(["patch", "-p0", "-s"], input=patch.encode(), cwd=out + "/tree/" + LIB, capture_output=True)
if r.returncode: sys.exit(r.stdout.decode() + r.stderr.decode())
def add(src, dst):
    os.makedirs(os.path.dirname(dst), exist_ok=True); shutil.copyfile(src, dst)
for root, _, names in os.walk(H + "/stage/buildscript"):
    for n in names:
        s = os.path.join(root, n); add(s, out + "/tree/" + BS + "/" + os.path.relpath(s, H + "/stage/buildscript"))
for root, _, names in os.walk(os.path.dirname(os.path.abspath(__file__)) + "/extra-bs"):
    for n in names:
        s = os.path.join(root, n); add(s, out + "/tree/" + BS + "/" + os.path.relpath(s, os.path.dirname(os.path.abspath(__file__)) + "/extra-bs"))
json.dump({"version": 1, "id": os.path.basename(out), "lane": "H294", "title": "Portable build scripts: a script declares what it asks of the host, version probes answered by a stand-in compiler, keys carry declared inputs",
           "bases": bases, "deletes": []}, open(out + "/stage.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(len(bases), "bases")
