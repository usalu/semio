"""🗜️ Retire an obsolete ticket input view only after a complete verified portable archive exists."""
import hashlib,json,os,shutil,stat,subprocess,sys,tarfile,time
from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
sys.dont_write_bytecode=True
ticket=Path(__file__).resolve().parent
spec=spec_from_file_location("volume",ticket/"compact-input-proof.py")
volume=module_from_spec(spec);spec.loader.exec_module(volume)
name=sys.argv[1]
if name not in {"linux-g215","source-retry"}:raise ValueError(name)
source=volume.MOUNT/name
archive=ticket/"🗑️generated"/"routes"/(name+"-retired.tar.gz")
def snapshot():
    h=hashlib.sha256();count=0
    for base,dirs,files in os.walk(source,followlinks=False):
        dirs.sort();files.sort()
        for entry in dirs+files:
            path=Path(base)/entry;s=path.lstat();relative=path.relative_to(source)
            h.update(os.fsencode(relative));h.update(repr((s.st_ino,s.st_size,s.st_mode,s.st_ctime_ns)).encode());count+=1
    return count,h.hexdigest()
def idle():
    use=subprocess.run(["/usr/sbin/lsof","-nP","+f","--",volume.MOUNT],capture_output=True,text=True,timeout=30)
    if use.returncode not in {0,1} or use.stderr or any(str(source) in line for line in use.stdout.splitlines()):raise RuntimeError("view in use")
if source.resolve()!=source or not source.is_dir() or archive.exists():raise ValueError(source)
volume.observe();idle()
initial=snapshot()
stage=archive.with_suffix(".pending")
if not stage.exists():
    with stage.open("xb") as output:
        subprocess.run(["/usr/bin/tar","-czf","-","-C",volume.MOUNT,name],stdout=output,check=True)
checked=0
with tarfile.open(stage,"r|gz") as tar:
    for member in tar:
        path=volume.MOUNT/member.name
        if ".." in path.parts:raise ValueError(path)
        if path.name.startswith("._") and not os.path.lexists(path):
            target=path.with_name(path.name[2:])
            if not target.is_relative_to(source) or not os.path.lexists(target) or not member.isreg():raise ValueError(path)
            if tar.extractfile(member).read(4)!=bytes.fromhex("00051607"):raise ValueError(path)
            continue
        if not path.is_relative_to(source):raise ValueError(path)
        if path==source:continue
        info=path.lstat()
        if member.mode!=stat.S_IMODE(info.st_mode):raise ValueError(path)
        if member.isreg():
            if member.size!=info.st_size:raise ValueError(path)
            with path.open("rb") as current:
                if hashlib.file_digest(tar.extractfile(member),"sha256").digest()!=hashlib.file_digest(current,"sha256").digest():raise ValueError(path)
        elif member.issym():
            if os.readlink(path)!=member.linkname:raise ValueError(path)
        elif member.islnk():
            if not path.samefile(volume.MOUNT/member.linkname):raise ValueError(path)
        elif not member.isdir() or not stat.S_ISDIR(info.st_mode):raise ValueError(path)
        checked+=1
if checked!=initial[0] or snapshot()!=initial:raise RuntimeError("input changed during capture")
idle();os.link(stage,archive);stage.unlink()
quarantine=source.with_name(name+".verified-retirement")
if quarantine.exists():raise ValueError(quarantine)
os.rename(source,quarantine);shutil.rmtree(quarantine)
print(json.dumps(dict(view=name,checked=checked,archive=str(archive),archiveBytes=archive.stat().st_size,identity=initial[1])),flush=True)
