"""🐧 Reconcile guest-layer output with the system CPIO reader and OCI alignment rules."""
from pathlib import Path
from tempfile import TemporaryDirectory
import hashlib
import os
import subprocess
import zlib
t=Path(__file__).resolve().parent
s=(t/"run-linux-guest.py").read_text()
compile(s,"run-linux-guest.py","exec")
with TemporaryDirectory(dir=t/"🗑️generated") as tmp:
    p=Path(tmp)
    (p/"initramfs").write_bytes(b"base123")
    root=p/"🗑️generated/devcontainer-base/rootfs.cpio.gz"
    root.parent.mkdir(parents=True)
    root.write_bytes(b"root")
    for oci in (False,True):
        dest=p/str(oci)
        dest.mkdir()
        env=dict(store=p,scratch=dest,ticket=p)
        exec("import os,atexit,gzip,tempfile,shutil\nfrom pathlib import Path",env)
        if oci:os.environ["SEMIO_GUEST_OCI"]="1"
        else:os.environ.pop("SEMIO_GUEST_OCI",None)
        exec(s[s.index("initrd_path=scratch/"):s.index("fleet_readers=os.")],env)
        body=b"qualified-data"*2048
        env["file"]("probe",body,0o100755)
        env["file"]("TRAILER!!!",b"",0)
        exec(s[s.index("layer.close()"):s.index("if prepare_dashboard:\n    print")],env)
        raw=(dest/"probe-initrd").read_bytes()
        assert raw[:8]==b"base123\0"
        parser=zlib.decompressobj(16+zlib.MAX_WBITS)
        archive=parser.decompress(raw[8:])
        assert parser.eof
        subprocess.run(["cpio","-i","probe"],cwd=dest,input=archive,check=True,capture_output=True)
        probe=dest/"probe"
        assert probe.read_bytes()==body and os.access(probe,os.X_OK)
        tail=parser.unused_data
        assert tail==(bytes((-(len(raw)-len(tail)))%4)+root.read_bytes() if oci else b"")
        print("OCI" if oci else "plain",len(archive),hashlib.sha256(archive).hexdigest(),len(tail))
