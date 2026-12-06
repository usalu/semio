"""🗂️ Compare APFS directory modes and xattrs under umask 022."""
import ctypes,json,os,stat,subprocess,tempfile
from pathlib import Path
base=Path(__file__).resolve().parent/"🗑️generated"
lib=ctypes.CDLL("/usr/lib/libSystem.B.dylib",use_errno=True)
lib.setxattr.argtypes=[ctypes.c_char_p,ctypes.c_char_p,ctypes.c_void_p,ctypes.c_size_t,ctypes.c_uint32,ctypes.c_int]
lib.getxattr.argtypes=[ctypes.c_char_p,ctypes.c_char_p,ctypes.c_void_p,ctypes.c_size_t,ctypes.c_uint32,ctypes.c_int]
old=os.umask(0o022)
try:
 with tempfile.TemporaryDirectory(prefix="clone-mode-",dir=base) as raw:
  root=Path(raw); source=root/"source"; source.mkdir()
  for mode in (0o777,0o770,0o2777,0o1777,0o3770):
   path=source/oct(mode);path.mkdir();path.chmod(mode)
   assert lib.setxattr(os.fsencode(path),b"org.semio.clone-test",b"directory",9,0,0)==0
  results={}
  for method in ("cp-cR","native-worker"):
   target=root/method
   if method=="cp-cR": p=subprocess.run(["/bin/cp","-cR",str(source),str(target)],capture_output=True)
   else: p=subprocess.run([os.environ["SEMIO_NATIVE_CLONE_TEST_REPO"],"--clone-source-snapshot-v1"],input=json.dumps({"source":str(source),"target":str(target)}).encode(),capture_output=True)
   assert p.returncode==0,(method,p.stderr)
   if method=="native-worker": assert json.loads(p.stdout)=={"cloned":True}
   rows=[]
   for mode in (0o777,0o770,0o2777,0o1777,0o3770):
    path=target/oct(mode); buffer=ctypes.create_string_buffer(100);size=lib.getxattr(os.fsencode(path),b"org.semio.clone-test",buffer,100,0,0)
    rows.append({"sourceMode":oct(mode),"targetMode":oct(stat.S_IMODE(path.stat().st_mode)),"xattr":buffer.raw[:size].decode() if size>=0 else None})
   results[method]=rows
  (base/"routes/apfs-native-directory-modes-v3.json").write_text(json.dumps(results,indent=2)+"\n")
  print(json.dumps(results))
finally: os.umask(old)
