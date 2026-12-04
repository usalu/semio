"""🐧️ Boots a disconnected Linux kernel with a real, pinned native dispatcher and local sealed cache."""
import gzip
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import zipfile

checkout=Path.cwd()
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
boot=generated/"linux-guest"
repo=Path(sys.argv[1])
sources=json.loads(Path(sys.argv[2]).read_bytes())
assert all(row.endswith(" → @iarna/toml") for row in sources["unresolved"]) and repo.read_bytes()[:4]==b"\x7fELF"
front="🧰️framework/🛍️products/🦑️repo/🔨️modules"
registry_path=front+"/🚀️launcher/🗂️registry/🔣️.json"
workspace_schema=front+"/🚀️launcher/📦️workspaces/🧬️schema/🔣️.json"
launch=json.loads((checkout/registry_path).read_bytes())
pinned=next(row for row in launch["runtimes"]["bun"]["distributions"] if (row["platform"],row["arch"],row["libc"])==("linux","arm64","musl"))
compressed=boot/"bun-linux.zip"
assert compressed.stat().st_size==pinned["bytes"] and hashlib.sha256(compressed.read_bytes()).hexdigest()==pinned["sha256"]
with zipfile.ZipFile(compressed) as archive:
    bun=archive.read(next(path for path in archive.namelist() if path.endswith("/bun")))
assert bun[:4]==b"\x7fELF"

class Archive:
    def __init__(self):
        self.body=bytearray()
        self.parents=set()

    def write(self,path,body,mode):
        filename=path.encode()+b"\x00"
        fields=(len(self.body)+1,mode,0,0,1,0,len(body),0,0,0,0,len(filename),0)
        self.body.extend(b"070701"+b"".join(f"{field:08x}".encode() for field in fields)+filename)
        self.body.extend(b"\x00"*(-len(self.body)%4))
        self.body.extend(body)
        self.body.extend(b"\x00"*(-len(self.body)%4))

    def mkdir(self,path):
        if path in self.parents or path==".": return
        self.mkdir(str(Path(path).parent))
        self.write(path,b"",0o40755)
        self.parents.add(path)

    def file(self,path,body,mode=0o100644):
        self.mkdir(str(Path(path).parent))
        self.write(path,body,mode)

archive=Archive()
archive.file("repo",repo.read_bytes(),0o100755)
runtime="runtime/bun/"+pinned["sha256"]
archive.file(runtime+"/bun",bun,0o100755)
archive.file(runtime+"/.toolchain.json",json.dumps({"archive":pinned["sha256"],"executable":hashlib.sha256(bun).hexdigest()}).encode())
archive.file("lib/ld-musl-aarch64.so.1",(boot/"guest-musl").read_bytes(),0o100755)
archive.file("usr/lib/libc.musl-aarch64.so.1",b"/lib/ld-musl-aarch64.so.1",0o120777)
for package,digest in [
    ("libstdc++","2302e766d4e4926038ec166ecb85837ee884576115236ddb565e3a5fca4a11d7"),
    ("libgcc","369aaa6e9d099a737bad6dd3e6c2fe7bb1547ca26d22b94ee0411228f709b403"),
]:
    apk=boot/(package+".apk")
    assert hashlib.sha256(apk.read_bytes()).hexdigest()==digest
    with tarfile.open(apk,"r:gz",ignore_zeros=True) as libraries:
        for member in libraries:
            if not member.name.startswith("usr/lib/"): continue
            if member.issym(): archive.file(member.name,member.linkname.encode(),0o120777)
            elif member.isfile(): archive.file(member.name,libraries.extractfile(member).read(),0o100755)
for source in set(sources["files"]+[registry_path,workspace_schema,launch["language"]["protocol"]]):
    archive.file("fixture/"+source,(checkout/source).read_bytes())
installed=checkout/"node_modules/@iarna/toml"
assert json.loads((installed/"package.json").read_bytes())["version"]=="2.2.5"
assert '"@iarna/toml@2.2.5"' in (checkout/"bun.lock").read_text()
for source in installed.iterdir():
    if source.is_file() and (source.suffix==".js" or source.name=="package.json"):
        archive.file("fixture/"+front+"/📚️library/🏗️build/📥️inputs/node_modules/@iarna/toml/"+source.name,source.read_bytes())
archive.file("fixture/📋️project.json",b"{}")
archive.file("fixture/package.json",b'{"workspaces":["p/core"]}')
archive.file("fixture/p/core/package.json",b'{"name":"@private/remote-cache-test","type":"module"}')
archive.file("fixture/verify.ts",(ticket/"verify-remote-cache-linux.ts").read_bytes())
archive.file("remote-cache-init",f"""#!/bin/sh
export PATH=/bin:/sbin:/usr/bin:/usr/sbin
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
for module in virtio_pci virtio_mmio virtio_console; do /bin/busybox modprobe "$module"; done
attempt=0
while [ ! -c /dev/hvc0 ] && [ "$attempt" -lt 30 ]; do /bin/busybox sleep 0.1; attempt=$((attempt + 1)); done
if [ -c /dev/hvc0 ]; then exec >/dev/hvc0 2>&1; fi
/bin/busybox ip link set lo up
export SEMIO_RUNTIME_CACHE=/runtime SEMIO_FLEET_FETCH=off HOME=/tmp LANG=C
cd /fixture
/bin/busybox uname -srm
/{runtime}/bun /fixture/verify.ts
/bin/busybox sync
/bin/busybox sleep 0.2
/bin/busybox poweroff -f
""".encode(),0o100755)
archive.write("TRAILER!!!",b"",0)

with tempfile.TemporaryDirectory(prefix="rc-linux-",dir=generated) as scratch:
    directory=Path(scratch)
    initrd,serial=directory/"initrd",directory/"serial"
    original=(boot/"initramfs").read_bytes()
    initrd.write_bytes(original+b"\x00"*(-len(original)%4)+gzip.compress(archive.body,compresslevel=2,mtime=0))
    serial.touch()
    completed=subprocess.run([boot/"vfkit","--cpus","2","--memory","1024","--kernel",boot/"Image","--initrd",initrd,
                              "--kernel-cmdline","console=hvc0 rdinit=/remote-cache-init panic=-1","--device",f"virtio-serial,logFilePath={serial}"],
                             capture_output=True,timeout=100,check=False)
    output=serial.read_text(errors="replace")
    print(output)
    if completed.stderr: print(completed.stderr.decode(errors="replace"),file=sys.stderr)
    assert completed.returncode==0 and "SEMIO_NATIVE_REMOTE_CACHE_LINUX_PASS" in output and "Linux" in output
