"""🪪 Revalidate the installed owner's birth and executable without fencing it."""
import ctypes,datetime,hashlib,json,os,re,stat,subprocess
from pathlib import Path

ticket=Path(__file__).parent
lock=Path(".cache/f/daemon.lock")
before=lock.read_bytes()
if len(before)>8192:
    raise ValueError("unexpected owner record size")
owner=json.loads(before)
pid=owner["pid"]
env={**os.environ,"LC_ALL":"C"}
row=subprocess.run(["ps","-p",str(pid),"-o","pid=,ppid=,lstart="],capture_output=True,check=True,env=env,timeout=4,text=True).stdout.strip().split(maxsplit=2)
if len(row)!=3 or int(row[0])!=pid:
    raise ValueError("owner process disappeared")
born=datetime.datetime.strptime(row[2],"%a %b %d %H:%M:%S %Y").timestamp()
boot=subprocess.run(["sysctl","-n","kern.boottime"],capture_output=True,check=True,env=env,timeout=4,text=True).stdout
epoch=re.search(r"sec = ([0-9]+), usec = ([0-9]+)",boot)
if not epoch or int(epoch[1])!=owner["bootMs"]//1000 or int(born)!=owner["startMs"]//1000:
    raise ValueError("recorded boot or process start disagrees with kernel")
libproc=ctypes.CDLL("/usr/lib/libproc.dylib")
libproc.proc_pidpath.argtypes=[ctypes.c_int,ctypes.c_void_p,ctypes.c_uint32]
libproc.proc_pidpath.restype=ctypes.c_int
buf=ctypes.create_string_buffer(4096)
if libproc.proc_pidpath(pid,buf,len(buf))<=0:
    raise ValueError("unable to read kernel executable path")
executable=Path(os.fsdecode(buf.value))
expected=Path.home()/"Library/Application Support/semio/fleet/entry/native/repo"
if executable!=expected:
    raise ValueError("unexpected executable path")
digest=hashlib.sha256()
with os.fdopen(os.open(executable,os.O_RDONLY|os.O_NOFOLLOW),"rb") as f:
    first=os.fstat(f.fileno())
    if not stat.S_ISREG(first.st_mode) or not 0<first.st_size<128*1024**2:
        raise ValueError("unexpected executable file")
    count=0
    while block:=f.read(1024**2):
        count+=len(block)
        if count>first.st_size:
            raise ValueError("executable grew during read")
        digest.update(block)
    last=os.fstat(f.fileno())
stamp=lambda s:(s.st_dev,s.st_ino,s.st_size,s.st_mtime_ns,s.st_ctime_ns)
if stamp(first)!=stamp(last) or stamp(last)!=stamp(executable.lstat()) or count!=first.st_size or before!=lock.read_bytes():
    raise ValueError("owner or executable changed during read")
lastrow=subprocess.run(["ps","-p",str(pid),"-o","pid=,ppid=,lstart="],capture_output=True,check=True,env=env,timeout=4,text=True).stdout.strip().split(maxsplit=2)
if lastrow!=row:
    raise ValueError("owner process identity changed")
out=ticket/"🗑️generated/current-owner-identity-1330.json"
result={"pid":pid,"parentPid":int(row[1]),"origin":owner["originId"],"bootSecond":int(epoch[1]),"processBirthSecond":int(born),
        "lockSha256":hashlib.sha256(before).hexdigest(),"executableSha256":digest.hexdigest(),"executableBytes":count}
with out.open("x") as f:
    json.dump(result,f)
print(json.dumps(result))
