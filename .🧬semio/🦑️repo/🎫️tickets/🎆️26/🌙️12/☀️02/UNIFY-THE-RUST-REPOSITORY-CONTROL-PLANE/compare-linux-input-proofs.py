"""📂️ Compare two terminal guest source views to identify recoverable duplicate inputs."""
import hashlib,json,os,stat,time
from pathlib import Path
root=Path("/Volumes/semio-input-proof")
left,right=root/"linux-g215",root/"linux-g215-rust"
same=blocks=0
diff=[]
start=time.monotonic()
def fingerprint(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").digest()
for directory,dirs,files in os.walk(left,followlinks=False):
    current=Path(directory)
    for name in dirs+files:
        a=current/name
        relative=a.relative_to(left);b=right/relative
        ainfo=a.lstat()
        try:binfo=b.lstat()
        except FileNotFoundError:
            diff.append(str(relative));continue
        mode=stat.S_IFMT(ainfo.st_mode)
        if ainfo.st_mode!=binfo.st_mode:
            diff.append(str(relative));continue
        if stat.S_ISDIR(mode):continue
        if stat.S_ISLNK(mode):matches=os.readlink(a)==os.readlink(b)
        elif stat.S_ISREG(mode):matches=ainfo.st_size==binfo.st_size and fingerprint(a)==fingerprint(b)
        else:matches=False
        if matches:
            same+=1;blocks+=ainfo.st_blocks
        else:diff.append(str(relative))
print(json.dumps(dict(identical=same,blocks=blocks*512,different=len(diff),examples=diff[:30],seconds=time.monotonic()-start)),flush=True)
