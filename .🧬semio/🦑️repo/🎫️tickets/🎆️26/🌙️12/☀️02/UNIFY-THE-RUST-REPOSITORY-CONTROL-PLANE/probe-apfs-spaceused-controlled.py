import ctypes,hashlib,json,os,plistlib,struct,subprocess,tempfile,time
from pathlib import Path
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();paths={"source":root,"rust":root/".cache/b/r/m"}
class Attr(ctypes.Structure):_fields_=[("bitmapcount",ctypes.c_ushort),("reserved",ctypes.c_uint16),("commonattr",ctypes.c_uint32),("volattr",ctypes.c_uint32),("dirattr",ctypes.c_uint32),("fileattr",ctypes.c_uint32),("forkattr",ctypes.c_uint32)]
lib=ctypes.CDLL(None,use_errno=True);lib.getattrlist.argtypes=[ctypes.c_char_p,ctypes.POINTER(Attr),ctypes.c_void_p,ctypes.c_size_t,ctypes.c_ulong];a=Attr(5,0,0,0x80800000,0,0,0)
def observe(path):
 b=ctypes.create_string_buffer(64);t=time.monotonic_ns();rc=lib.getattrlist(os.fsencode(path),ctypes.byref(a),b,len(b),0);ms=(time.monotonic_ns()-t)/1e6
 if rc:raise OSError(ctypes.get_errno(),"getattrlist")
 length,used=struct.unpack_from("=IQ",b.raw);t=time.monotonic_ns();v=subprocess.run(["repo","--lang=en","tools","exec","--light","diskutil","--","info","-plist",str(path)],capture_output=True,check=True,timeout=10);elapsed=(time.monotonic_ns()-t)/1e6;d=plistlib.loads(v.stdout);return {"path":str(path),"dev":os.stat(path).st_dev,"fsid":os.statvfs(path).f_fsid,"getattrLength":length,"getattrPackedHex":b.raw[:length].hex(),"getattrUsed":used,"getattrMs":ms,"diskutilMs":elapsed,"diskutilUsed":d.get("CapacityInUse"),"mountPoint":d.get("MountPoint"),"filesystem":d.get("FilesystemType"),"deviceIdentifier":d.get("DeviceIdentifier"),"containerReference":d.get("APFSContainerReference")}

def call(tool,*args):return subprocess.run(["repo","--lang=en","tools","exec","--light",tool,"--",*map(str,args)],capture_output=True,check=True,timeout=60).stdout
area=Path(tempfile.mkdtemp(prefix="apfs-owned-",dir=G)).resolve();image=area/"probe.sparseimage";mount=area/"one";mount2=area/"two";mount.mkdir();mount2.mkdir();disk=None;verified=False;attached_started=False
try:
 call("hdiutil","create","-size","256m","-fs","APFS","-type","SPARSE","-volname","semio-proof-one",image)
 attached_started=True;attached=plistlib.loads(call("hdiutil","attach","-nobrowse","-plist","-mountpoint",mount,image));entities=attached["system-entities"]; devices=[e["dev-entry"] for e in entities if e.get("mount-point")==str(mount)];assert len(devices)==1;volume_device=devices[0];info=plistlib.loads(call("diskutil","info","-plist",mount));container=info["APFSContainerReference"];assert info["MountPoint"]==str(mount) and info["DeviceIdentifier"]==Path(volume_device).name
 images=plistlib.loads(call("hdiutil","info","-plist"))["images"];matched=[e for e in images if Path(e.get("image-path","/")).resolve()==image and any(x.get("dev-entry")==volume_device for x in e.get("system-entities",[]))];assert len(matched)==1;disks=[x["dev-entry"] for x in matched[0]["system-entities"] if x.get("content-hint")=="GUID_partition_scheme"];assert len(disks)==1;disk=disks[0];verified=True
 try:
  call("diskutil","apfs","addVolume",container,"APFS","semio-proof-two","-mountpoint",mount2);info2=plistlib.loads(call("diskutil","info","-plist",mount2));assert info2["MountPoint"]==str(mount2) and info2["APFSContainerReference"]==container and info2["DeviceIdentifier"]!=info["DeviceIdentifier"]; sibling=True
 except subprocess.CalledProcessError as e:
  print("sibling unavailable",e.stdout.decode(errors="replace"),e.stderr.decode(errors="replace"));sibling=False
 rows=[]
 for stage in ("before","after","removed"):
  if stage=="after":
   with open(mount/"allocation","wb") as f:f.write(os.urandom(4*1024*1024));f.flush();os.fsync(f.fileno())
  if stage=="removed":(mount/"allocation").unlink()
  one=observe(mount);actor=os.environ.get("SEMIO_APFS_DIRECT");direct=None
  if actor:
   reply=subprocess.run([actor,str(mount)],capture_output=True,text=True,timeout=10);direct={"code":reply.returncode,"stdout":reply.stdout.strip(),"stderr":reply.stderr};assert reply.returncode==0 and reply.stdout.strip()=="Some("+str(one["diskutilUsed"])+")",direct
  test_binary=os.environ.get("SEMIO_APFS_TEST_BINARY");test=None
  if test_binary:
   env=dict(os.environ,SEMIO_TEST_APFS_VOLUME=str(mount),SEMIO_TEST_APFS_USED=str(one["diskutilUsed"]));args=[test_binary];name=os.environ.get("SEMIO_APFS_TEST_NAME");args.extend([name,"--exact"] if name else []);probe=subprocess.run(args,env=env,capture_output=True,text=True,timeout=60);test={"code":probe.returncode,"stdout":probe.stdout,"stderr":probe.stderr};assert probe.returncode==0 and "1 passed" in probe.stdout, test
  rows.append({"stage":stage,"one":one,"two":observe(mount2) if sibling else None,"rustTest":test,"directRust":direct})
 result={"backing":str(image),"backingDevice":disk,"container":container,"rows":rows};(G/"routes/apfs-spaceused-controlled.json").write_text(json.dumps(result,indent=2));print(json.dumps(result))
finally:
 if verified:call("hdiutil","detach",disk)
 if not attached_started or verified:
  import shutil;shutil.rmtree(area)
