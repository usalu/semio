import ctypes, os, pathlib, plistlib, subprocess, sys
root=pathlib.Path(sys.argv[1]).resolve()
root.mkdir()
image=root/"resize.sparseimage"
backup=root/"backup.sparseimage"
seed=root/"seed"
seed.mkdir()
(seed/"sentinel").write_text("semio scratch verification")
mount=root/"m"
mount.mkdir()
def run(*a, **k):
 print(*a,flush=True)
 return subprocess.run(a,check=True,**k)
h="/usr/bin/hdiutil"
d="/usr/sbin/diskutil"
def attach():
 data=subprocess.check_output([h,"attach","-plist","-nobrowse","-mountpoint",str(mount),str(image)])
 return plistlib.loads(data)["system-entities"][0]["dev-entry"]
def info(step):
 print(step,image.stat().st_blocks*512,flush=True)
try:
 run(h,"create","-size","2g","-format","UDSP","-layout","GPTSPUD","-fs","APFS","-volname","SemioScratch","-srcfolder",str(seed),str(image))
 device=attach()
 try:
  assert (mount/"sentinel").read_text()=="semio scratch verification"
  with (mount/"deleted").open("xb") as f:
   data=os.urandom(4*1024*1024)
   for i in range(344):
    f.write(data)
   f.flush()
   os.fsync(f.fileno())
  (mount/"deleted").unlink()
 finally:
  run(h,"detach",device)
 info("before")
 clonefile=ctypes.CDLL(None,use_errno=True).clonefile
 clonefile.argtypes=[ctypes.c_char_p,ctypes.c_char_p,ctypes.c_int]
 clonefile.restype=ctypes.c_int
 assert clonefile(os.fsencode(image),os.fsencode(backup),0)==0,ctypes.get_errno()
 assert image.stat().st_size==backup.stat().st_size
 device=attach()
 try:
  details=plistlib.loads(subprocess.check_output([d,"info","-plist",str(mount)]))
  run(d,"apfs","resizeContainer",details["APFSContainerReference"],"805306368")
 finally:
  run(h,"detach",device)
 run(h,"resize","-imageonly","-sectors","2097152",str(image))
 info("after shrink")
 run(h,"compact",str(image),"-batteryallowed")
 info("after compact")
 run(h,"resize","-imageonly","-sectors","4194304",str(image))
 device=attach()
 try:
  details=plistlib.loads(subprocess.check_output([d,"info","-plist",str(mount)]))
  assert (mount/"sentinel").read_text()=="semio scratch verification"
  run(d,"apfs","resizeContainer",details["APFSContainerReference"],"0")
 finally:
  run(h,"detach",device)
 device=attach()
 try:
  assert (mount/"sentinel").read_text()=="semio scratch verification"
  run(d,"verifyVolume",str(mount))
 finally:
  run(h,"detach",device)
 info("after grow")
 os.replace(backup,image)
 device=attach()
 try:
  assert (mount/"sentinel").read_text()=="semio scratch verification"
  run(d,"verifyVolume",str(mount))
 finally:
  run(h,"detach",device)
 info("after rollback")
finally:
 attached=plistlib.loads(subprocess.check_output([h,"info","-plist"]))
 if image.is_file() and all(item.get("image-path")!=str(image) for item in attached["images"]):
  image.unlink()
