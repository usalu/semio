"""🐧 Run the compiled capacity-ledger tests inside an isolated ARM64 Linux kernel."""
from pathlib import Path
import gzip,hashlib,json,os,re,struct,subprocess,sys,tempfile

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
guest=generated/"linux-guest"
plan=json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
assert plan["id"]==os.environ["SEMIO_HOST_CAPACITY_GRANT"] and plan["memoryMegabytes"]>=1024
subject=Path(sys.argv[1]).resolve(strict=True)
case={"inventory":"inventory_preserves_distinct_native_names","listing":"listing_refuses_a_replaced_directory","workspace":""}[sys.argv[2] if len(sys.argv)>2 else "inventory"]
body=subject.read_bytes()
assert body[:6]==b"\x7fELF\x02\x01" and struct.unpack_from("<H",body,18)[0]==183
offset=struct.unpack_from("<Q",body,32)[0]
size,count=struct.unpack_from("<HH",body,54)
assert not any(struct.unpack_from("<I",body,offset+i*size)[0]==3 for i in range(count))
def record(name,data,mode,index):
    leaf=name.encode()+bytes(1)
    fields=[index,mode,0,0,1,0,len(data),0,0,0,0,len(leaf),0]
    header=b"070701"+b"".join(f"{value:08x}".encode() for value in fields)+leaf
    return header+bytes(-len(header)%4)+data+bytes(-len(data)%4)
init=b"""#!/usr/bin/busybox sh
set -eu
bb=/usr/bin/busybox
finish() { code=$?; echo INVENTORY_TESTS_EXIT $code; $bb poweroff -f; }
trap finish EXIT
$bb mkdir -p /proc /dev /tmp/ledger /bin
$bb mount -t proc proc /proc
$bb mount -t devtmpfs devtmpfs /dev
$bb mount -t tmpfs -o size=32m tmpfs /tmp/ledger
for app in sh sleep true false; do $bb ln -sf /usr/bin/busybox /bin/$app; done
export PATH=/bin:/usr/bin SEMIO_TEST_ARTIFACT_DIR=/tmp/ledger
echo INVENTORY_KERNEL $($bb uname -srm)
echo INVENTORY_LIST_BEGIN
/ledger-tests inventory_preserves_distinct_native_names --list
echo INVENTORY_LIST_END
/ledger-tests inventory_preserves_distinct_native_names --test-threads=1 --nocapture
"""
init=init.replace(b"inventory_preserves_distinct_native_names",case.encode("ascii"))
overlay=b"".join(record(name,data,mode,i) for i,(name,data,mode) in enumerate((("ledger-init",init,0o100755),("ledger-tests",body,0o100755),("TRAILER!!!",b"",0)),1))
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    root=Path(scratch)
    base=(guest/"initramfs").read_bytes()
    initrd=root/"initrd"
    initrd.write_bytes(base+bytes(-len(base)%4)+gzip.compress(overlay,compresslevel=2,mtime=0))
    serial=root/"serial.log"
    result=subprocess.run([guest/"vfkit","--cpus","2","--memory","768","--kernel",guest/"Image","--initrd",initrd,"--kernel-cmdline","console=hvc0 rdinit=/ledger-init panic=-1","--device","virtio-serial,logFilePath="+str(serial)],cwd=root,capture_output=True,timeout=75)
    output=serial.read_text(errors="replace").replace("\r","") if serial.exists() else ""
    (generated/("routes/linux-inventory-native-names.serial" if len(sys.argv)==2 else f"routes/linux-{sys.argv[2]}-workspace.serial")).write_text(output)
    assert result.returncode==0 and "INVENTORY_TESTS_EXIT 0" in output,output[-4500:]
    passed=int(re.search(r"test result: ok\. (\d+) passed; 0 failed",output).group(1))
    listed=output.split("INVENTORY_LIST_BEGIN\n",1)[1].split("INVENTORY_LIST_END",1)[0]
    discovered=re.findall(r"^(.+): test$",listed,re.M)
    assert len(set(discovered))==passed and all((name+" ... ok") in output for name in discovered)
    if case:assert len(discovered)==1 and discovered[0].endswith("::"+case) and passed==1
    else:assert any(name.endswith("::listing_refuses_a_replaced_directory") for name in discovered) and passed>1
    print(json.dumps({"sha256":hashlib.sha256(body).hexdigest(),"passed":passed,"kernel":re.search(r"INVENTORY_KERNEL ([^\n]+)",output).group(1)}))
