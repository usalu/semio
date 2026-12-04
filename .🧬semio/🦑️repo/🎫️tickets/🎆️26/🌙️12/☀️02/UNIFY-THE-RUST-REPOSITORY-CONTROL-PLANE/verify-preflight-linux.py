"""🐧 Runs native Rust fixtures in a private disconnected ARM64 Linux guest."""

import gzip
from pathlib import Path
import re
import subprocess
import sys
import tempfile


generated = Path(__file__).resolve().parent / "🗑️generated"
boot = generated / "linux-guest"
source = Path(sys.argv[1])
with source.open("rb") as stream:
    is_elf = stream.read(4) == b"\x7fELF"
test = source if is_elf else Path(re.search(r"Executable unittests .*? \((.+?)\)", source.read_text())[1])
expected = int(sys.argv[2]) if len(sys.argv) > 2 else 4
archive = bytearray()


def entry(name, content, mode):
    filename = name.encode() + b"\x00"
    fields = (len(archive) + 1, mode, 0, 0, 1, 0, len(content), 0, 0, 0, 0, len(filename), 0)
    archive.extend(b"070701" + b"".join(f"{field:08x}".encode() for field in fields) + filename)
    archive.extend(b"\x00" * (-len(archive) % 4) + content)
    archive.extend(b"\x00" * (-len(archive) % 4))


entry("preflight-tests", test.read_bytes(), 0o100755)
entry("preflight-init", b"""#!/bin/sh
export PATH=/bin:/sbin:/usr/bin:/usr/sbin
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
if /bin/busybox mkdir /preflight-fixture &&
   /bin/busybox mount -t tmpfs -o size=32m tmpfs /preflight-fixture; then
  export SEMIO_TEST_ARTIFACT_DIR=/preflight-fixture SEMIO_TEST_LINUX_EXCHANGE=1
  if /preflight-tests --test-threads=1; then
    echo SEMIO_PREFLIGHT_NATIVE_KERNEL_PASS
  fi
fi
/bin/busybox sync
/bin/busybox sleep 0.2
/bin/busybox poweroff -f
""", 0o100755)
entry("TRAILER!!!", b"", 0)

with tempfile.TemporaryDirectory(prefix="preflight-linux-", dir=generated) as scratch:
    area = Path(scratch)
    initrd, serial = area / "initrd", area / "serial"
    initial = (boot / "initramfs").read_bytes()
    initrd.write_bytes(initial + b"\x00" * (-len(initial) % 4) + gzip.compress(archive, compresslevel=2, mtime=0))
    serial.touch()
    result = subprocess.run([boot / "vfkit", "--cpus", "2", "--memory", "1024", "--kernel", boot / "Image",
                             "--initrd", initrd, "--kernel-cmdline", "console=hvc0 rdinit=/preflight-init panic=-1",
                             "--device", f"virtio-serial,logFilePath={serial}"], capture_output=True, timeout=100, check=False)
    output = serial.read_text(errors="replace")
    print("\n".join(output.splitlines()[-24:]))
    if result.returncode:
        print(result.stderr.decode(errors="replace"), file=sys.stderr)
    assert result.returncode == 0 and "SEMIO_PREFLIGHT_NATIVE_KERNEL_PASS" in output
    assert f"{expected} passed; 0 failed" in output and "Initramfs unpacking failed" not in output
