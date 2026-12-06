from pathlib import Path
import gzip,hashlib,json,os,subprocess,tempfile,urllib.request,tarfile,io,zlib,base64
T=Path(__file__).resolve().parent;G=T/"🗑️generated";K=G/"linux-guest";plan=json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN","{}"));assert os.environ.get("SEMIO_HOST_CAPACITY_GRANT")==plan.get("id") and plan.get("memoryMegabytes",0)>=1024
actor=G/"linux-scheduler-birth-probe"
def cpio(name,data,mode,i):
 name=name.encode()+b"\0";fields=[i,mode,0,0,1,0,len(data),0,0,0,0,len(name),0];row=b"070701"+b"".join(f"{x:08x}".encode() for x in fields)+name;row+=b"\0"*((-len(row))%4);row+=data;return row+b"\0"*((-len(row))%4)
url="https://dl-cdn.alpinelinux.org/alpine/v3.22/main/aarch64/"
index=urllib.request.urlopen(url+"APKINDEX.tar.gz",timeout=30).read(); index_sha=hashlib.sha256(index).hexdigest(); index_tar=tarfile.open(fileobj=io.BytesIO(index),mode="r:gz"); index_text=index_tar.extractfile("APKINDEX").read().decode(); rows={}
for row in index_text.split("\n\n"):
 fields={line[0]:line[2:] for line in row.splitlines() if len(line)>2 and line[1]==":"};
 if "P" in fields:rows[fields["P"]]=fields
packages={};extra=[]
for name in ["procps-ng","libproc2","libintl","libncursesw","utmps-libs","skalibs-libs"]:
 row=rows[name]; filename=name+"-"+row["V"]+".apk"; raw=urllib.request.urlopen(url+filename,timeout=30).read(); pieces=[];rest=raw
 while rest:
  z=zlib.decompressobj(31);data=z.decompress(rest);n=len(rest)-len(z.unused_data);assert n>0;pieces.append((rest[:n],data));rest=z.unused_data
 assert len(pieces)==3 and row["C"]=="Q1"+base64.b64encode(hashlib.sha1(pieces[1][0]).digest()).decode();control=tarfile.open(fileobj=io.BytesIO(pieces[1][1]));metadata=control.extractfile(".PKGINFO").read().decode();expected=next(x.split(" = ",1)[1] for x in metadata.splitlines() if x.startswith("datahash = "));assert hashlib.sha256(pieces[2][0]).hexdigest()==expected;packages[filename]=hashlib.sha256(raw).hexdigest()
 with tarfile.open(fileobj=io.BytesIO(pieces[2][1])) as tar:
  for member in tar:
   path=member.name.lstrip("./")
   if path=="bin/ps" or path=="usr/bin/ps" or path.startswith("usr/lib/"):
    if member.isfile():extra.append((path,tar.extractfile(member).read(),0o100755))
    elif member.issym():extra.append((path,member.linkname.encode(),0o120777))
extra.append(("lib/ld-musl-aarch64.so.1",(K/"guest-musl").read_bytes(),0o100755));extra.append(("usr/lib/libc.musl-aarch64.so.1",b"/lib/ld-musl-aarch64.so.1",0o120777))
entries=[("probe",actor.read_bytes(),0o100755),("usr/bin/sleep",b"busybox",0o120777),("usr/bin/mount",b"busybox",0o120777),("usr/bin/poweroff",b"busybox",0o120777),("proc",b"",0o40755)]
entries+=extra
archive=b"".join(cpio(n,d,m,i+1) for i,(n,d,m) in enumerate(entries))+cpio("TRAILER!!!",b"",0,99)
with tempfile.TemporaryDirectory(prefix="birth-linux-",dir=G) as tmp:
 d=Path(tmp);base=(K/"initramfs").read_bytes();initrd=d/"initrd";initrd.write_bytes(base+b"\0"*((-len(base))%4)+gzip.compress(archive,compresslevel=2,mtime=0));log=d/"serial.log";cmd=[str(K/"vfkit"),"--cpus","2","--memory","768","--kernel",str(K/"Image"),"--initrd",str(initrd),"--kernel-cmdline","console=hvc0 rdinit=/probe panic=-1","--device","virtio-serial,logFilePath="+str(log)];r=subprocess.run(cmd,cwd=d,capture_output=True,timeout=100);serial=log.read_text(errors="replace") if log.exists() else "";(G/"routes/linux-scheduler-birth-guest.log").write_text(serial);print(json.dumps({"exit":r.returncode,"sha256":hashlib.sha256(actor.read_bytes()).hexdigest(),"indexSha256":index_sha,"packages":packages,"evidence":serial[-4000:]}));assert r.returncode==0 and ("LINUX_BIRTH_PASS" in serial or "LINUX_BIRTH_UNAVAILABLE" in serial)
