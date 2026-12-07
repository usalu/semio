"""🐧 Boot a bounded offline ARM64 guest with a declared executable and fixture files."""
import gzip
import importlib.util
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

def boot(actor, assets, generated, memory, log):
    guest = generated / "linux-guest"
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location("owned_guest", generated.parent / "run-linux-owned-child-guest.py")
    helpers = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helpers)
    with tempfile.TemporaryDirectory(prefix="tool-guest-", dir=generated) as scratch:
        scratch = Path(scratch)
        image = scratch / "initrd"
        actor_bytes=actor.read_bytes()
        helpers.static_arm64_elf(actor_bytes)
        assets["repo"]=(actor_bytes,0o100755)
        with image.open("wb") as stream, (guest/"initramfs").open("rb") as base:
            shutil.copyfileobj(base,stream,1<<20)
            stream.write(bytes((-stream.tell())%4))
            with gzip.GzipFile(fileobj=stream, mode="wb", compresslevel=1, mtime=0) as layer:
                directories = sorted({str(p) for name in assets for p in Path(name).parents if str(p)!="."}, key=lambda p:(len(Path(p).parts),p))
                inode=1
                for name in directories:
                    layer.write(helpers.newc(name,b"",0o40755,inode)); inode+=1
                for name,(body,mode) in assets.items():
                    layer.write(helpers.newc(name,body,mode,inode)); inode+=1
                layer.write(helpers.newc("TRAILER!!!",b"",0,inode))
        serial=scratch/"serial"
        try:
            run=subprocess.run([guest/"vfkit","--cpus","1","--memory",str(memory),"--kernel",guest/"Image","--initrd",image,
                "--kernel-cmdline","console=hvc0 rdinit=/probe panic=-1","--device","virtio-serial,logFilePath="+str(serial)],capture_output=True,timeout=100)
        finally:
            if serial.exists():
                shutil.copyfile(serial, log)
        lines = log.read_text(errors="replace").splitlines()
        return run, lines
