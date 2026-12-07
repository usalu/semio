"""📦️ Preserve superseded private link proofs using independently verified Zstandard dictionary frames."""
from compression import zstd
from pathlib import Path
import argparse, hashlib, json, os, shutil, stat, struct, subprocess, tempfile, time

base = Path(__file__).resolve().parent / "🗑️generated" / "cs"
block = 1024 * 1024
anchor = base / "resident-direct-75eed279b92f" / "repo"
def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()
def dictionary(stream, offset):
    stream.seek(max(0, offset-block))
    data = stream.read(3*block)
    return zstd.ZstdDict(data, is_raw=True) if data else None
def decode(archive, output=None):
    digest = hashlib.sha256()
    with archive.open("rb") as source, anchor.open("rb") as reference:
        header = json.loads(source.readline())
        if header["base"] != sha(anchor):
            raise ValueError("reference digest mismatch")
        offset = 0
        while size := source.read(4):
            payload = source.read(struct.unpack(">I",size)[0])
            chunk = zstd.decompress(payload,zstd_dict=dictionary(reference,offset))
            digest.update(chunk)
            if output is not None:
                output.write(chunk)
            offset += len(chunk)
    if digest.hexdigest() != header["sha256"] or offset != header["size"]:
        raise ValueError("archive digest mismatch")
def unused(path):
    result = subprocess.run(["/usr/sbin/lsof","-t","--",path],capture_output=True,timeout=20)
    return result.returncode == 1 and not result.stdout and not result.stderr and str(path) not in subprocess.check_output(["ps","-axo","command="],text=True)
def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--restore",type=Path)
    parser.add_argument("--target-gib",type=float,default=18.5)
    parser.add_argument("--limit",type=int,default=0)
    args=parser.parse_args()
    if args.restore:
        with args.restore.with_suffix("").open("xb") as restored:
            decode(args.restore,restored)
        shutil.copystat(args.restore,args.restore.with_suffix(""))
        return
    reference_digest=sha(anchor)
    if anchor.resolve()!=anchor: raise ValueError(anchor)
    scripts=" ".join(p.read_text(errors="replace") for p in base.parent.parent.iterdir() if p.suffix in {".ts",".py",".rs",".sh",".mjs"})
    files=sorted((p for p in base.glob("*/repo") if not p.is_symlink() and p.is_file()),key=lambda p:abs(p.stat().st_size-anchor.stat().st_size))
    archived=0
    for path in files:
        if shutil.disk_usage(base).free>args.target_gib*2**30: break
        s=path.lstat()
        final=path.with_suffix(".zd")
        if (path==anchor or path.resolve()!=path or not stat.S_ISREG(s.st_mode) or s.st_nlink!=1
            or path.parent.name in scripts or time.time()-s.st_mtime<10800 or final.exists() or not unused(path)): continue
        header=dict(base=reference_digest,sha256=sha(path),size=s.st_size)
        with tempfile.NamedTemporaryFile(dir=path.parent,delete=False) as staging:
            temp=Path(staging.name)
        try:
            with temp.open("wb") as out, path.open("rb") as source, anchor.open("rb") as reference:
                out.write(json.dumps(header).encode()+bytes([10]))
                while chunk:=source.read(block):
                    frame=zstd.compress(chunk,level=2,zstd_dict=dictionary(reference,source.tell()-len(chunk)))
                    out.write(struct.pack(">I",len(frame)));out.write(frame)
            if temp.stat().st_blocks*4>=s.st_blocks*3: continue
            decode(temp)
            if path.stat().st_ctime_ns!=s.st_ctime_ns or not unused(path): continue
            shutil.copystat(path,temp);os.link(temp,final)
            if path.stat().st_ctime_ns!=s.st_ctime_ns: continue
            path.unlink()
            archived+=1
            print(json.dumps(dict(file=path.parent.name,sha256=header["sha256"],saved=(s.st_blocks-temp.stat().st_blocks)*512)),flush=True)
        finally:
            temp.unlink(missing_ok=True)
        if args.limit and archived>=args.limit:break
if __name__=="__main__":main()
