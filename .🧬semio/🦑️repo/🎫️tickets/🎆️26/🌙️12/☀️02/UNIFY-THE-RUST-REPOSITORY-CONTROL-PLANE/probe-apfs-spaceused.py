import ctypes,hashlib,json,os,plistlib,struct,subprocess,tempfile,time
from pathlib import Path
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();paths={"source":root,"rust":root/".cache/b/r/m"}
class Attr(ctypes.Structure):_fields_=[("bitmapcount",ctypes.c_ushort),("reserved",ctypes.c_uint16),("commonattr",ctypes.c_uint32),("volattr",ctypes.c_uint32),("dirattr",ctypes.c_uint32),("fileattr",ctypes.c_uint32),("forkattr",ctypes.c_uint32)]
lib=ctypes.CDLL(None,use_errno=True);lib.getattrlist.argtypes=[ctypes.c_char_p,ctypes.POINTER(Attr),ctypes.c_void_p,ctypes.c_size_t,ctypes.c_ulong];a=Attr(5,0,0,0x80800000,0,0,0)
def observe(path):
 b=ctypes.create_string_buffer(64);t=time.monotonic_ns();rc=lib.getattrlist(os.fsencode(path),ctypes.byref(a),b,len(b),0);ms=(time.monotonic_ns()-t)/1e6
 if rc:raise OSError(ctypes.get_errno(),"getattrlist")
 length,used=struct.unpack_from("=IQ",b.raw);t=time.monotonic_ns();v=subprocess.run(["repo","--lang=en","tools","exec","--light","diskutil","--","info","-plist",str(Path("/System/Volumes/Data") if path==root else path)],capture_output=True,check=True,timeout=10);elapsed=(time.monotonic_ns()-t)/1e6;d=plistlib.loads(v.stdout);return {"path":str(path),"dev":os.stat(path).st_dev,"fsid":os.statvfs(path).f_fsid,"getattrLength":length,"getattrPackedHex":b.raw[:length].hex(),"getattrUsed":used,"getattrMs":ms,"diskutilMs":elapsed,"diskutilUsed":d.get("CapacityInUse"),"mountPoint":d.get("MountPoint"),"filesystem":d.get("FilesystemType"),"deviceIdentifier":d.get("DeviceIdentifier"),"containerReference":d.get("APFSContainerReference")}
rows=[]
with tempfile.TemporaryDirectory(prefix="apfs-space-",dir=G) as scratch:
 for stage in ("before","after","removed"):
  if stage=="after":
   with open(Path(scratch)/"allocation","wb") as f:f.write(os.urandom(4*1024*1024));f.flush();os.fsync(f.fileno())
  if stage=="removed":(Path(scratch)/"allocation").unlink()
  rows.append({"stage":stage,"values":{key:observe(path) for key,path in paths.items()}})
report={"volattr":"0x80800000","spaceused":"0x00800000","info":"0x80000000","bitmapcount":5,"rows":rows};(G/"routes/apfs-spaceused-probe.json").write_text(json.dumps(report,indent=2));print(json.dumps(report))
