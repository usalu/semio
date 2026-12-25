"""📌️ Switches the build copy between the exact Rust inputs its helper tools and component were compiled from (pin, so nothing is compiled again) and the newer data files the web bundle needs (unpin). Shooting's own files always stay. Usage: python3 -I <this file> <copy> pin|unpin <component run>"""
import hashlib, json, os, re, shutil, subprocess, sys

copy, mode, run = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3]
cache, aside, store = "/Users/ueli/Documents/semio/.cache/b", copy + "-newer", "/Volumes/semio-store/v1/blobs"
own = "✏️s/🔌️plugins/🎥️shooting/"


def put(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if os.path.lexists(path):
        os.remove(path)
    with open(path, "wb") as out:
        out.write(data)


if mode == "unpin":
    count = 0
    for folder, _, files in os.walk(aside):
        for name in files:
            source = os.path.join(folder, name)
            put(os.path.join(copy, os.path.relpath(source, aside)), open(source, "rb").read())
            count += 1
    shutil.rmtree(aside, ignore_errors=True)
    sys.exit(print(count, "newer files back"))
if os.path.exists(aside):
    sys.exit("already pinned")
wanted, record = {}, f"{cache}/r/m/components/runs/{run}/r/provenance"
mirror = re.compile(r"/\.cache/w/[0-9a-f]+/")
for name in os.listdir(record):
    if name.startswith("cargo-unit"):
        data = json.load(open(os.path.join(record, name)))
        for index, kind, digest in data["inputs"]:
            path = data["strings"][index] if isinstance(index, int) else index
            relative = mirror.split(path)[1] if mirror.search(path) else path[len(copy) + 1:] if path.startswith(copy + "/") else None
            if kind == "file" and relative and digest:
                wanted[relative] = digest
print(len(wanted), "inputs known")
lost = 0
for path, digest in sorted(wanted.items()):
    blob = f"{store}/{digest[:2]}/{digest}"
    target = os.path.join(copy, path)
    if path.startswith(own) or not os.path.isfile(target) or path.endswith("Cargo.lock"):
        continue
    present = open(target, "rb").read()
    if hashlib.sha256(present).hexdigest() == digest:
        continue
    data = open(blob, "rb").read() if os.path.exists(blob) else subprocess.run(["git", "show", "HEAD:" + path], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, cwd="/Users/ueli/Documents/semio").stdout
    if hashlib.sha256(data).hexdigest() != digest:
        lost += 1
        print("NO ARCHIVED VERSION", path)
        continue
    put(os.path.join(aside, path), present)
    put(target, data)
    print("pinned", path[-110:])
print("without archive:", lost)
