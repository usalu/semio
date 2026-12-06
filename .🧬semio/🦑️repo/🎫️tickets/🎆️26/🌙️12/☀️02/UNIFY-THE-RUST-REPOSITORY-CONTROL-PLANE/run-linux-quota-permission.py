from pathlib import Path
import gzip,hashlib,json,os,subprocess,tempfile
T=Path(__file__).resolve().parent;G=T/"🗑️generated";K=G/"linux-guest";plan=json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN","{}"));assert os.environ.get("SEMIO_HOST_CAPACITY_GRANT")==plan.get("id") and plan.get("memoryMegabytes",0)>=1024
actor=G/"linux-quota-permission-probe"
def cpio(name,data,mode,i):
 name=name.encode()+b"\0";fields=[i,mode,0,0,1,0,len(data),0,0,0,0,len(name),0];row=b"070701"+b"".join(f"{x:08x}".encode() for x in fields)+name;row+=b"\0"*((-len(row))%4);row+=data;return row+b"\0"*((-len(row))%4)
archive=cpio("probe",actor.read_bytes(),0o100755,1)+cpio("TRAILER!!!",b"",0,99)
with tempfile.TemporaryDirectory(prefix="quota-linux-",dir=G) as tmp:
 d=Path(tmp);base=(K/"initramfs").read_bytes();initrd=d/"initrd";initrd.write_bytes(base+b"\0"*((-len(base))%4)+gzip.compress(archive,compresslevel=2,mtime=0));log=d/"serial.log";cmd=[str(K/"vfkit"),"--cpus","2","--memory","768","--kernel",str(K/"Image"),"--initrd",str(initrd),"--kernel-cmdline","console=hvc0 rdinit=/probe panic=-1","--device","virtio-serial,logFilePath="+str(log)];r=subprocess.run(cmd,cwd=d,capture_output=True,timeout=100);serial=log.read_text(errors="replace") if log.exists() else "";(G/"routes/linux-quota-permission-guest.log").write_text(serial);print(json.dumps({"exit":r.returncode,"sha256":hashlib.sha256(actor.read_bytes()).hexdigest(),"evidence":serial[-2000:]}));assert r.returncode==0 and "QUOTA_PERMISSION_PASS" in serial and "UNPRIVILEGED_CHILD_EXIT Some(0)" in serial
