"""🧹️ Deletes named trash overlays below ~/.l/3f08 and measures what each really held: the bytes no other file shares (APFS private size), the entries, and the free space before and after.
It refuses a name that is not trash, a folder in use or mounted, and (except the overlay of our own ended run) one without a complete list from overlay-rescue.py.
When the stage has a new overlay under the old name, lock and processes of that name belong to the new one.
Usage: python3 -I overlay-delete.py <trash name>..."""
import ctypes,fcntl,json,os,re,stat,struct,subprocess,sys,time
BASE="/Users/ueli/.l/3f08/";RESCUE=os.path.expanduser("~/.local/share/semio/overlay-rescue-2026-12-27/");OWN="trash-st-overlay-gc-3e4325"
libc=ctypes.CDLL("/usr/lib/libSystem.B.dylib",use_errno=True)
class Attributes(ctypes.Structure): _fields_=[("count",ctypes.c_ushort),("reserved",ctypes.c_uint16),("common",ctypes.c_uint32),("volume",ctypes.c_uint32),("directory",ctypes.c_uint32),("file",ctypes.c_uint32),("fork",ctypes.c_uint32)]
wanted=Attributes(5,0,0,0,0,0,0x8);buffer=ctypes.create_string_buffer(32)
def private(path):
    if libc.getattrlist(os.fsencode(path),ctypes.byref(wanted),buffer,32,ctypes.c_ulong(0x21)): return None
    return struct.unpack_from("<q",buffer.raw,4)[0]
def free(): row=os.statvfs(BASE);return row.f_bavail*row.f_frsize
if sys.argv[1]=="--probe": print(private(sys.argv[2]),os.lstat(sys.argv[2]).st_size);sys.exit()
def plain(name): return re.sub(r"^trash-(?:2-)?","",name)
def held(path):
    if not os.path.exists(path): return False
    with open(path,"a") as handle:
        try: fcntl.flock(handle,fcntl.LOCK_EX|fcntl.LOCK_NB);return False
        except BlockingIOError: return True
for name in sys.argv[1:]:
    root=BASE+name
    if not re.fullmatch(r"trash-(?:2-)?st-[A-Za-z0-9._-]+-[0-9a-f]{6}",name) or not os.path.isdir(root) or os.path.islink(root): print(name,"refused: no trash overlay");continue
    if name!=OWN and not os.path.exists(RESCUE+name+"/list.json"): print(name,"refused: not compared yet");continue
    fresh=os.path.isdir(BASE+plain(name))
    if held(root+".lock") or not fresh and held(BASE+plain(name)+".lock"): print(name,"refused: lock held");continue
    if root+"/" in subprocess.run(["mount"],capture_output=True,text=True).stdout: print(name,"refused: mounted");continue
    if (name if fresh else plain(name)) in "".join(line for line in subprocess.run(["ps","-Axww","-o","command="],capture_output=True,text=True).stdout.splitlines(True) if "overlay-delete.py" not in line): print(name,"refused: a process names it");continue
    if subprocess.run(["sh","-c",'lsof -n 2>/dev/null | grep -qF "$1"',"sh",root+"/"]).returncode==0: print(name,"refused: open files");continue
    while os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/quiet")): time.sleep(10)
    before,begin,entries,own,unknown=free(),time.time(),0,0,0
    for top in (root,root+".real"):
        if not os.path.isdir(top): continue
        for folder,folders,files in os.walk(top,topdown=False,followlinks=False):
            for entry in files+folders:
                path=os.path.join(folder,entry);info=os.lstat(path);entries+=1
                if stat.S_ISDIR(info.st_mode): os.rmdir(path);continue
                if stat.S_ISREG(info.st_mode):
                    size=private(path)
                    if size is None: unknown+=1
                    else: own+=size
                os.unlink(path)
        os.rmdir(top);entries+=1
    after=free();print(json.dumps({"overlay":name,"entries":entries,"privateMB":round(own/1e6,1),"unmeasured":unknown,"freeBeforeGB":round(before/1e9,2),"freeAfterGB":round(after/1e9,2),"changeMB":round((after-before)/1e6),"seconds":round(time.time()-begin)}),flush=True)
