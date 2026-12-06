"""🐧 Run the exact private capacity actor in a bounded disconnected Linux guest."""
from pathlib import Path
import gzip,hashlib,json,os,subprocess,tempfile
T=Path(__file__).resolve().parent;G=T/"🗑️generated";K=G/"linux-guest";probe=G/"linux-cgroup-guest-probe";record={"probeSha256":hashlib.sha256(probe.read_bytes()).hexdigest(),"materials":{},"target":"aarch64-unknown-linux-musl","sha256":"none"};actor=probe
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
assert sha(probe)==record["probeSha256"]
plan=json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN","{}"));assert os.environ.get("SEMIO_HOST_CAPACITY_GRANT") and plan.get("id")==os.environ["SEMIO_HOST_CAPACITY_GRANT"] and plan.get("memoryMegabytes",0)>=1024,"owned VM capacity required"
for path,digest in {**record["materials"],**record.get("probeMaterials",{})}.items():assert sha(Path(path))==digest,("material drift",path)
def cpio(name,data,mode,ino):
 name=name.encode()+b"\0";fields=[ino,mode,0,0,1,0,len(data),0,0,0,0,len(name),0];header=b"070701"+b"".join(f"{x:08x}".encode() for x in fields);row=header+name;row+=b"\0"*((-len(row))%4);row+=data;row+=b"\0"*((-len(row))%4);return row
entries=[("policy.json",Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json").read_bytes(),0o100644),("probe",probe.read_bytes(),0o100755),("actor",actor.read_bytes(),0o100755),("capacity-lock-conformance.json",(T/"capacity-lock-conformance.json").read_bytes(),0o100644),("capacity-lock-python-oracle.py",(T/"verify-capacity-lock-cross-process.py").read_bytes(),0o100644)]
archive=b"".join(cpio(name,data,mode,i+1) for i,(name,data,mode) in enumerate(entries))+cpio("TRAILER!!!",b"",0,99)
with tempfile.TemporaryDirectory(prefix="capacity-linux-",dir=G) as tmp:
 d=Path(tmp);base=(K/"initramfs").read_bytes();initrd=d/"initrd";initrd.write_bytes(base+b"\0"*((-len(base))%4)+gzip.compress(archive,compresslevel=2,mtime=0));log=d/"serial.log"
 cmd=[str(K/"vfkit"),"--cpus","2","--memory","768","--kernel",str(K/"Image"),"--initrd",str(initrd),"--kernel-cmdline","console=hvc0 rdinit=/probe panic=-1","--device","virtio-serial,logFilePath="+str(log)]
 run=subprocess.run(cmd,cwd=d,capture_output=True,timeout=100);serial=log.read_text(errors="replace") if log.exists() else "";(G/"routes/linux-cgroup-sampler-last.log").write_text(serial);assert run.returncode==0 and "SEMIO_CGROUP_SAMPLER_PASS" in serial and "SEMIO_CGROUP_SAMPLER_FAIL" not in serial,(run.returncode,serial[-6000:],run.stderr[-2000:])
 out={"version":1,"actorSha256":record["sha256"],"probeSha256":record["probeSha256"],"target":record["target"],"virtualizerExit":run.returncode,"serialSha256":hashlib.sha256(serial.encode()).hexdigest()};(G/"routes/linux-cgroup-sampler.json").write_text(json.dumps(out,indent=2));(G/"routes/linux-cgroup-sampler.log").write_text(serial);print(json.dumps(out))
