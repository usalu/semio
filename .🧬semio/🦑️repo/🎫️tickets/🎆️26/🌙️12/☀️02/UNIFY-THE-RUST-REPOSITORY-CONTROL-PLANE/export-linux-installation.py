"""📤 Export only the verified frontend and installation receipts from a read-only Linux disk."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
store = ticket / "🗑️generated"
generation, digest, *mode = sys.argv[1:]
assert all(re.fullmatch(r"[a-f0-9]{64}", value) for value in (generation, digest))
assert mode in ([], ["--host-reader"])
scratch = store / "linux-installation-export"
out = scratch / ("host-out" if mode else "out")
out.mkdir(parents=True, exist_ok=True)
root = scratch.resolve(strict=True)
assert not any(out.iterdir())
original = store / "linux-pristine"
boot = store / "linux-guest"
disk = original / "data.raw"
assert disk.is_file() and not disk.is_symlink() and disk.stat().st_size == 32 * 1024**3
mtime = disk.stat().st_mtime_ns


def entry(name, content, mode):
    path = name.encode() + b"\x00"
    fields = (1, mode, 0, 0, 1, 0, len(content), 0, 0, 0, 0, len(path), 0)
    header = b"070701" + b"".join(f"{field:08x}".encode() for field in fields) + path
    return header + bytes(-len(header) % 4) + content + bytes(-len(content) % 4)


def export_host():
    reader = scratch / "reader/e2fsprogs/1.47.4"
    program = reader / "sbin/debugfs"
    assert program.is_file() and not program.is_symlink()
    environment = dict(os.environ, DYLD_LIBRARY_PATH=str(reader / "lib") + ":/opt/homebrew/opt/gettext/lib")
    managed = "/home/.local/share/semio/repo"
    stored = f"{managed}/g/{generation}"
    for source, target in ((f"{managed}/current.json", "current.json"), (f"{stored}/pair.json", "pair.json"),
                           (f"{stored}/repo", "repo"), ("/home/.local/bin/repo", "selected")):
        subprocess.run([program, "-R", f'dump {source} "{out / target}"', disk], env=environment,
                       stdout=subprocess.DEVNULL, check=True, timeout=6)
    with (out / "selected").open("rb") as public:
        assert hashlib.file_digest(public, "sha256").hexdigest() == digest
    (out / "selected").unlink()
    (out / "repo").chmod(0o755)

def export_guest():
    initrd = scratch / "initrd"
    with initrd.open("wb") as stream:
        with (boot / "initramfs").open("rb") as source:
            shutil.copyfileobj(source, stream)
        stream.write(bytes(-stream.tell() % 4))
        payload = entry("probe", (ticket / "export-linux-installation.sh").read_bytes(), 0o100755)
        payload += entry("generation", generation.encode(), 0o100644)
        payload += entry("frontend-digest", digest.encode(), 0o100644)
        stream.write(gzip.compress(payload + entry("TRAILER!!!", b"", 0), compresslevel=2, mtime=0))
    serial = scratch / "serial.log"
    profile = (f"(version 1) (allow default) (deny file-write* (require-all (subpath "
               f"{json.dumps(str(ticket.parents[6]), ensure_ascii=False)}) "
               f"(require-not (subpath {json.dumps(str(root), ensure_ascii=False)}))))")
    args = ["/usr/bin/sandbox-exec", "-p", profile, boot / "vfkit", "--cpus", "1", "--memory", "768",
            "--kernel", boot / "Image", "--initrd", initrd,
            "--kernel-cmdline", "console=hvc0 rdinit=/probe panic=-1 quiet",
            "--device", f"virtio-blk,path={disk},readonly",
            "--device", f"virtio-blk,path={original / 'modloop.raw'},readonly",
            "--device", f"virtio-fs,sharedDir={out},mountTag=export",
            "--device", f"virtio-serial,logFilePath={serial}"]
    with (scratch / "virtualizer.log").open("wb") as log:
        result = subprocess.run(args, cwd=scratch, stdout=log, stderr=subprocess.STDOUT, timeout=100)
    proof = serial.read_text(errors="replace")
    print(proof[-2000:])
    assert result.returncode == 0 and "SEMIO_RETAINED_LINUX_INSTALLATION_PASS" in proof


if mode:
    export_host()
else:
    export_guest()
assert disk.stat().st_mtime_ns == mtime
assert json.loads((out / "current.json").read_bytes())["generation"] == generation
pair = json.loads((out / "pair.json").read_bytes())
assert pair["frontend"] == digest and pair["backend"] is None
with (out / "repo").open("rb") as frontend:
    header = frontend.read(20)
    frontend.seek(0)
    assert 20 <= (out / "repo").stat().st_size <= 96 * 1024**2
    assert header.startswith(b"\x7fELF\x02\x01") and header[18:20] == b"\xb7\x00"
    assert hashlib.file_digest(frontend, "sha256").hexdigest() == digest
print(json.dumps({"generation": generation, "sha256": digest, "bytes": (out / "repo").stat().st_size}))
