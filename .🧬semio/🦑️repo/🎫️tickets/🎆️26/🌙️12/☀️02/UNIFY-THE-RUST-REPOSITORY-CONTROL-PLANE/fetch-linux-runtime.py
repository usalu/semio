"""🍞 Seed a disconnected Linux guest from the pinned runtime registry and Alpine distribution."""
from pathlib import Path
import hashlib,json,urllib.request,shutil,tarfile,sys
ticket=Path(__file__).resolve().parent
checkout=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
g=ticket/"🗑️generated/linux-guest"
registry=checkout/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
runtime=json.loads(registry.read_bytes())["runtimes"]["bun"]
row=next(r for r in runtime["distributions"] if r["platform"]=="linux" and r["arch"]=="arm64" and r["libc"]=="musl")
def fetch(url,digest,target):
    if target.exists():
        with target.open("rb") as f:
            if hashlib.file_digest(f,"sha256").hexdigest()==digest:return
    with urllib.request.urlopen(url,timeout=60) as response,target.with_suffix(".partial").open("wb") as target_file:shutil.copyfileobj(response,target_file)
    with target.with_suffix(".partial").open("rb") as f:assert hashlib.file_digest(f,"sha256").hexdigest()==digest
    target.with_suffix(".partial").replace(target)
fetch(runtime["download"]["base"]+"/"+row["archive"],row["sha256"],g/"bun-linux.zip")
base="https://dl-cdn.alpinelinux.org/alpine/v3.24/releases/aarch64/"
name="alpine-minirootfs-3.24.4-aarch64.tar.gz"
with urllib.request.urlopen(base+name+".sha256") as r:digest=r.read().decode().split()[0]
fetch(base+name,digest,g/name)
with tarfile.open(g/name) as source:
    libs=[f for f in source if f.isfile() and f.name.lstrip("./") in {"lib/ld-musl-aarch64.so.1","usr/lib/ld-musl-aarch64.so.1"}]
    assert len(libs)==1
    (g/"guest-musl").write_bytes(source.extractfile(libs[0]).read())
print("Verified pinned Linux Bun archive and guest musl loader")

for name, path, digest in [
    ("libstdc++","libstdc%2B%2B-15.2.0-r5.apk","2302e766d4e4926038ec166ecb85837ee884576115236ddb565e3a5fca4a11d7"),
    ("libgcc","libgcc-15.2.0-r5.apk","369aaa6e9d099a737bad6dd3e6c2fe7bb1547ca26d22b94ee0411228f709b403")
]:
    fetch("https://dl-cdn.alpinelinux.org/alpine/v3.24/main/aarch64/"+path,digest,g/(name+".apk"))
