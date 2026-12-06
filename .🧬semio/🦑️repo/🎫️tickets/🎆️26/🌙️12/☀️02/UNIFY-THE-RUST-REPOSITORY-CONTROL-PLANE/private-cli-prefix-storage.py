"""🗜️ Store retired ticket binaries as verified lossless deltas against retained private archives."""
from compression import zstd
from pathlib import Path
import base64,gzip,hashlib,json,os,shutil,stat,subprocess,sys,tempfile,time,zlib

ticket=Path(__file__).parent
base=ticket/"🗑️generated/cs"
limit=160<<20
options={zstd.CompressionParameter.compression_level:2,zstd.CompressionParameter.window_log:27,zstd.CompressionParameter.enable_long_distance_matching:1}

def digest(p):
    with p.open("rb") as stream:return hashlib.file_digest(stream,"sha256").hexdigest()

def dictionary(path):
    with gzip.open(path,"rb") as stream:body=stream.read(limit+1)
    if len(body)>limit:raise ValueError("Reference too large")
    return zstd.ZstdDict(body,is_raw=True)

def envelope(path):
    with path.open("rb") as stream:
        header=stream.read(10)
        if header[:3]!=bytes.fromhex("1f8b08") or header[3] not in (0,8):raise ValueError("Unrecognized GZIP envelope")
        if header[3]:
            name=stream.read(512);end=name.index(0)+1;header+=name[:end]
        stream.seek(-8,2);trailer=stream.read(8)
    return header,trailer

def decode(delta,ref,header,trailer,destination=None):
    raw=hashlib.sha256();archive=hashlib.sha256()
    def emit(chunk):
        archive.update(chunk)
        if destination:destination.write(chunk)
    decompress=zstd.ZstdDecompressor(zstd_dict=ref.as_prefix,options={zstd.DecompressionParameter.window_log_max:28})
    compressor=zlib.compressobj(1,zlib.DEFLATED,-15)
    emit(header);length=0
    with delta.open("rb") as stream:
        while piece:=stream.read(1<<16):
            chunk=decompress.decompress(piece,1<<20)
            while True:
                length+=len(chunk)
                if length>limit:raise ValueError("Binary exceeds limit")
                raw.update(chunk);emit(compressor.compress(chunk))
                if decompress.needs_input or decompress.eof:break
                chunk=decompress.decompress(b"",1<<20)
    if not decompress.eof or decompress.unused_data:raise ValueError("Incomplete delta")
    emit(compressor.flush());emit(trailer);return raw.hexdigest(),archive.hexdigest()

def restore(manifest,target):
    row=json.loads(manifest.read_text())
    reference=base/row["reference"]
    if digest(reference)!=row["referenceSha256"]:raise ValueError("Reference changed")
    with target.open("xb") as out:
        actual=decode(manifest.with_name("repo.prefix.zst"),dictionary(reference),bytes.fromhex(row["header"]),bytes.fromhex(row["trailer"]),out)
    if actual!=(row["binarySha256"],row["archiveSha256"]):target.unlink();raise ValueError("Restored archive differs")
    os.chmod(target,row["mode"]);os.utime(target,ns=(row["mtimeNs"],row["mtimeNs"]))

def unused(path):
    result=subprocess.run(["/usr/sbin/lsof","-t","--",path],capture_output=True,timeout=10)
    return result.returncode==1 and not result.stdout and not result.stderr

def stamp(path):
    s=path.lstat();return s.st_dev,s.st_ino,s.st_size,s.st_ctime_ns,s.st_nlink

def archive():
    if base.resolve()!=base:raise ValueError("Physical private storage required")
    protected={str(json.loads(p.read_bytes())["reference"]) for p in base.glob("*/repo.prefix.json")}
    cutoff=time.time()-3*3600
    files=sorted((p for p in base.glob("*/repo.gz") if p.is_file() and not p.is_symlink() and p.stat().st_nlink==1 and p.stat().st_mtime<cutoff),key=lambda p:p.stat().st_size)
    scripts="\n".join(p.read_text(errors="replace") for p in ticket.iterdir() if p.is_file() and p.suffix in {".ts",".mjs",".py",".sh",".rs"})
    complete=0
    for at in range(0,len(files),12):
        group=files[at:at+12];refpath=group[0];ref=dictionary(refpath);refsha=digest(refpath)
        for path in group[1:]:
            delta=path.with_name("repo.prefix.zst");manifest=path.with_name("repo.prefix.json")
            if str(path.relative_to(base)) in protected or path.parent.name in scripts or delta.exists() or manifest.exists() or not unused(path):continue
            if shutil.disk_usage(base).free>=5*2**30:return
            initial=stamp(path);facts=path.stat();header,trailer=envelope(path)
            with tempfile.TemporaryDirectory(dir=path.parent,prefix=".pack-") as work:
                tmp=Path(work)/"body";encoded=zstd.ZstdCompressor(options=options,zstd_dict=ref.as_prefix)
                with gzip.open(path,"rb") as src,tmp.open("wb") as out:
                    while chunk:=src.read(1<<20):out.write(encoded.compress(chunk))
                    out.write(encoded.flush())
                del encoded
                if tmp.stat().st_size>=facts.st_size*.75:continue
                raw,recovered=decode(tmp,ref,header,trailer)
                if digest(path)!=recovered:continue
                row=dict(reference=str(refpath.relative_to(base)),referenceSha256=refsha,binarySha256=raw,archiveSha256=recovered,deltaSha256=digest(tmp),header=header.hex(),trailer=trailer.hex(),mode=stat.S_IMODE(facts.st_mode),mtimeNs=facts.st_mtime_ns,originalBytes=facts.st_size,deltaBytes=tmp.stat().st_size)
                index=Path(work)/"manifest";index.write_text(json.dumps(row)+"\n")
                if stamp(path)!=initial or digest(refpath)!=refsha or not unused(path):continue
                os.link(tmp,delta);os.link(index,manifest)
                if stamp(path)!=initial or not unused(path):continue
                path.unlink();complete+=1;print(complete,path.parent.name,row["originalBytes"]-row["deltaBytes"],shutil.disk_usage(base).free,flush=True)
if len(sys.argv)==4 and sys.argv[1]=="restore":restore(Path(sys.argv[2]),Path(sys.argv[3]))
elif len(sys.argv)==1:archive()
else:raise SystemExit("use restore <manifest> <new-gzip-path> or no arguments")
