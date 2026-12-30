"""🧪 Exercise local rename, retained open handle and no-replace link in ticket scratch."""
import os
from pathlib import Path
import tempfile


def sync_dir(path):
    fd=os.open(path,os.O_RDONLY)
    try: os.fsync(fd)
    finally: os.close(fd)


def main():
    generated=Path(__file__).parent/"🗑️generated"
    with tempfile.TemporaryDirectory(prefix="custody-primitive-",dir=generated) as directory:
        root=Path(directory);op=root/"op";op.mkdir();target=root/"target";stage=root/"stage";displaced=op/"displaced"
        target.write_bytes(b"old")
        stage.write_bytes(b"peer")
        with target.open("ab",buffering=0) as old:
            os.rename(target,displaced);sync_dir(root);sync_dir(op)
            target.write_bytes(b"concurrent")
            try: os.link(stage,target)
            except FileExistsError: pass
            else: raise AssertionError("no-replace link overwrote a concurrent target")
            old.write(b" late");os.fsync(old.fileno())
            assert target.read_bytes()==b"concurrent"
            assert displaced.read_bytes()==b"old late"
            try: os.link(displaced,target)
            except FileExistsError: pass
            else: raise AssertionError("recovery overwrote a concurrent target")
        target.unlink();os.link(displaced,target);sync_dir(root)
        assert target.read_bytes()==b"old late"
        target.unlink();os.link(stage,target);sync_dir(root)
        assert target.read_bytes()==b"peer" and displaced.read_bytes()==b"old late"
    print("same-volume rename, retained old handle, create-only install and recovery passed")


if __name__=="__main__": main()
