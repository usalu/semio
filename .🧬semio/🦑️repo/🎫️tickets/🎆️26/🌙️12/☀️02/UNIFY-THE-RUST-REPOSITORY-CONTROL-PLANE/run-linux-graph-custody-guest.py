"""🐧 Runs the three real graph storage leases in the ARM64 Linux guest."""
import gzip
import hashlib
import json
import shlex
import subprocess
import tarfile
import zipfile
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
guest = generated / "linux-guest"
example = generated / "linux-queue-interop/aarch64-unknown-linux-musl/debug/examples/graph-store-custody-interop"
module_disk = generated / "linux-pristine/modloop.raw"
dependencies = (root / "node_modules").resolve(strict=True)
work = generated / "linux-graph-custody-guest"
work.mkdir(exist_ok=True)
output = bytearray()

def entry(name, data, mode):
    fields = (len(output) + 1, mode, 0, 0, 1, 0, len(data), 0, 0, 0, 0, len(name.encode()) + 1, 0)
    output.extend(b"070701" + "".join(f"{value:08x}" for value in fields).encode() + name.encode() + b"\0")
    output.extend(bytes((-len(output)) % 4))
    output.extend(data)
    output.extend(bytes((-len(output)) % 4))

def file(name, data, executable=False):
    entry(name, data, 0o100755 if executable else 0o100644)

fixture = shlex.quote("./" + (ticket / "verify-directory-graph-custody.ts").relative_to(root).as_posix())
script = f"""#!/bin/sh
set -eu
trap '/bin/busybox sync; /bin/busybox poweroff -f' EXIT
/bin/busybox mkdir -p /proc /sys /dev /source /modules /work /checkout /usr/lib/modules
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox ln -s /proc/self/fd /dev/fd
/bin/busybox modprobe virtio_blk
/bin/busybox modprobe squashfs
/bin/busybox mount -t squashfs -o ro /dev/vda /modules
/bin/busybox mount --bind /modules/modules /usr/lib/modules
/bin/busybox modprobe virtiofs
/bin/busybox mount -t virtiofs -o ro checkout /source
/bin/busybox grep -E ' /source ' /proc/mounts | /bin/busybox grep -Eq ' ro(,| )'
/bin/busybox mount -t tmpfs -o size=256m,mode=0700 tmpfs /work
/bin/busybox mkdir -p /work/d /work/tmp /work/home /work/machine /work/top /work/owork
/bin/busybox modprobe overlay
/bin/busybox mount -t overlay overlay -o lowerdir=/source,upperdir=/work/top,workdir=/work/owork /checkout
/bin/busybox rm -f /checkout/node_modules
/bin/busybox mkdir /checkout/node_modules
/bin/busybox mount -t virtiofs -o ro deps /checkout/node_modules
/bin/busybox uname -sm
cd /checkout
export HOME=/work/home TMPDIR=/work/tmp SEMIO_MACHINE_STATE_DIRECTORY=/work/machine
export SEMIO_LANGUAGE=en SEMIO_DIRECTORY_WITNESS_ROOT=/work/d
export SEMIO_GRAPH_CUSTODY_BINARY=/graph-store-custody-interop SEMIO_NATIVE_STORAGE_BACKEND=directory-partition
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
/usr/bin/bun --no-install {fixture}
echo SEMIO_LINUX_GRAPH_CUSTODY_PASS
"""
file("probe", script.encode(), True)
elf = example.read_bytes()
assert elf[:4] == b"\x7fELF" and int.from_bytes(elf[18:20], "little") == 183
print("ARM64 worker SHA-256", hashlib.sha256(elf).hexdigest(), flush=True)
file("graph-store-custody-interop", elf, True)
with zipfile.ZipFile(guest / "bun-linux.zip") as archive:
    file("usr/bin/bun", archive.read("bun-linux-aarch64-musl/bun"), True)
file("lib/ld-musl-aarch64.so.1", (guest / "guest-musl").read_bytes(), True)
entry("usr/lib/libc.musl-aarch64.so.1", b"/lib/ld-musl-aarch64.so.1", 0o120777)
for package in ("libstdc++", "libgcc"):
    with tarfile.open(guest / (package + ".apk"), "r:gz", ignore_zeros=True) as archive:
        for member in archive:
            if not member.name.startswith("usr/lib/"):
                continue
            if member.issym():
                entry(member.name, member.linkname.encode(), 0o120777)
            elif member.isfile():
                file(member.name, archive.extractfile(member).read(), True)
entry("TRAILER!!!", b"", 0)
base = (guest / "initramfs").read_bytes()
initrd = work / "initrd"
initrd.write_bytes(base + bytes((-len(base)) % 4) + gzip.compress(bytes(output), compresslevel=2, mtime=0))
serial = work / "serial.log"
serial.write_bytes(b"")
command = [guest / "vfkit", "--cpus", "2", "--memory", "1280", "--kernel", guest / "Image",
           "--initrd", initrd, "--kernel-cmdline", "console=hvc0 rdinit=/probe panic=-1",
           "--device", f"virtio-serial,logFilePath={serial}", "--device", "virtio-rng",
           "--device", f"virtio-fs,sharedDir={root},mountTag=checkout",
           "--device", f"virtio-fs,sharedDir={dependencies},mountTag=deps",
           "--device", f"virtio-blk,path={module_disk},readonly"]
source_deny = f"(require-all (subpath {json.dumps(str(root), ensure_ascii=False)}) (require-not (subpath {json.dumps(str(work), ensure_ascii=False)})))"
sandbox = ["/usr/bin/sandbox-exec", "-p", f"(version 1) (allow default) (deny file-write* {source_deny})"]
with (work / "virtualizer.log").open("wb") as stream:
    run = subprocess.run(sandbox + command, cwd=work, stdout=stream, stderr=subprocess.STDOUT, timeout=145)
text = serial.read_text(errors="replace")
print("\n".join(text.splitlines()[-36:]))
assert run.returncode == 0 and "SEMIO_LINUX_GRAPH_CUSTODY_PASS" in text
