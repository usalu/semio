import gzip
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
from zipfile import ZipFile


ROOT = Path.cwd()
TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
BOOT = GENERATED / "linux-guest"
REGISTRY = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"


def newc_entry(archive, name, data, mode):
    filename = name.encode() + b"\x00"
    fields = (len(archive) + 1, mode, 0, 0, 1, 0, len(data), 0, 0, 0, 0, len(filename), 0)
    archive.extend(b"070701" + b"".join(f"{field:08x}".encode() for field in fields) + filename)
    archive.extend(b"\x00" * (-len(archive) % 4))
    archive.extend(data)
    archive.extend(b"\x00" * (-len(archive) % 4))


def main():
    test = Path(sys.argv[1])
    runtime = json.loads(REGISTRY.read_bytes())["runtimes"]["bun"]
    pinned = next(row for row in runtime["distributions"] if (row["platform"], row["arch"], row["libc"]) == ("linux", "arm64", "musl"))
    zipped = BOOT / "bun-linux.zip"
    assert zipped.stat().st_size == pinned["bytes"] and hashlib.sha256(zipped.read_bytes()).hexdigest() == pinned["sha256"]
    archive = bytearray()
    with ZipFile(zipped) as source:
        bun = source.read("bun-linux-aarch64-musl/bun")
    assert bun[:4] == b"\x7fELF"
    newc_entry(archive, "loader-bun", bun, 0o100755)
    newc_entry(archive, "loader-tests.mjs", test.read_bytes(), 0o100644)
    for folder in ("lib", "usr", "usr/lib"):
        newc_entry(archive, folder, b"", 0o40755)
    newc_entry(archive, "lib/ld-musl-aarch64.so.1", (BOOT / "guest-musl").read_bytes(), 0o100755)
    newc_entry(archive, "usr/lib/libc.musl-aarch64.so.1", b"/lib/ld-musl-aarch64.so.1", 0o120777)
    for package, digest in [
        ("libstdc++", "2302e766d4e4926038ec166ecb85837ee884576115236ddb565e3a5fca4a11d7"),
        ("libgcc", "369aaa6e9d099a737bad6dd3e6c2fe7bb1547ca26d22b94ee0411228f709b403"),
    ]:
        file = BOOT / (package + ".apk")
        assert hashlib.sha256(file.read_bytes()).hexdigest() == digest
        with tarfile.open(file, "r:gz", ignore_zeros=True) as libraries:
            for member in libraries:
                if not member.name.startswith("usr/lib/"):
                    continue
                if member.issym():
                    newc_entry(archive, member.name, member.linkname.encode(), 0o120777)
                elif member.isfile():
                    newc_entry(archive, member.name, libraries.extractfile(member).read(), 0o100755)
    newc_entry(archive, "loader-init", b"""#!/bin/sh
export PATH=/bin:/sbin:/usr/bin:/usr/sbin HOME=/tmp LANG=C SEMIO_LANGUAGE=en SEMIO_TEST_ARTIFACT_DIR=/tmp
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
for module in virtio_pci virtio_mmio virtio_console; do /bin/busybox modprobe "$module"; done
attempt=0
while [ ! -c /dev/hvc0 ] && [ "$attempt" -lt 30 ]; do
  /bin/busybox sleep 0.1
  attempt=$((attempt + 1))
done
if [ -c /dev/hvc0 ]; then exec >/dev/hvc0 2>&1; fi
/bin/busybox mkdir -p /tmp
/bin/busybox uname -srm
/loader-bun --version
if /loader-bun test --test-name-pattern 'the portable bootstrap authenticates' /loader-tests.mjs; then
  echo SEMIO_NATIVE_LINUX_LOADER_PASS
fi
/bin/busybox sync
/bin/busybox sleep 0.2
/bin/busybox poweroff -f
""", 0o100755)
    newc_entry(archive, "TRAILER!!!", b"", 0)
    with tempfile.TemporaryDirectory(prefix="loader-linux-", dir=GENERATED) as scratch:
        area = Path(scratch)
        initrd, serial = area / "initrd", area / "serial"
        initial = (BOOT / "initramfs").read_bytes()
        initrd.write_bytes(initial + b"\x00" * (-len(initial) % 4) + gzip.compress(archive, compresslevel=2, mtime=0))
        serial.touch()
        process = subprocess.run(
            [BOOT / "vfkit", "--cpus", "2", "--memory", "1024", "--kernel", BOOT / "Image",
             "--initrd", initrd, "--kernel-cmdline", "console=hvc0 rdinit=/loader-init panic=-1",
             "--device", f"virtio-serial,logFilePath={serial}"],
            capture_output=True, timeout=100, check=False,
        )
        output = serial.read_text(errors="replace")
        print("\n".join(output.splitlines()[-34:]))
        if process.returncode:
            print(process.stderr.decode(errors="replace"), file=sys.stderr)
        assert process.returncode == 0 and "SEMIO_NATIVE_LINUX_LOADER_PASS" in output and "Initramfs unpacking failed" not in output


if __name__ == "__main__":
    main()
