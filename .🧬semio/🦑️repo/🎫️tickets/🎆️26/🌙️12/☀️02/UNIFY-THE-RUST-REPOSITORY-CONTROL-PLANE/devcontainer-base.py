"""🐳 Materialize the declared ARM64 devcontainer base as a verified guest-only root filesystem."""
import gzip, hashlib, io, json, os, re, shutil, stat, sys, tarfile, urllib.request
from pathlib import Path, PurePosixPath
t = Path(__file__).resolve().parent
g = t / "🗑️generated/devcontainer-base"
g.mkdir(exist_ok=True)
registry = "https://mcr.microsoft.com/v2/devcontainers/base/"
repo = next(path for path in t.parents if (path/".devcontainer/Dockerfile").is_file())
reference = re.search(r"^FROM mcr\.microsoft\.com/devcontainers/base:ubuntu-24\.04@(sha256:[a-f0-9]{64})$", (repo/".devcontainer/Dockerfile").read_text(), re.M)[1]
manifest_types = "application/vnd.docker.distribution.manifest.v2+json, application/vnd.oci.image.manifest.v1+json"
def get(url, accept=manifest_types):
    return urllib.request.urlopen(urllib.request.Request(url,headers={"Accept":accept}),timeout=120)
def verified(path,digest,accept=manifest_types):
    with get(registry+path,accept) as response:
        raw=response.read(65537)
    if len(raw)>65536 or "sha256:"+hashlib.sha256(raw).hexdigest()!=digest:
        raise ValueError("OCI metadata digest or extent changed: "+path)
    return json.loads(raw)
index=verified("manifests/"+reference,reference,"application/vnd.oci.image.index.v1+json")
platforms={}
for descriptor in index["manifests"]:
    platform=descriptor["platform"]
    if platform["os"]!="linux":continue
    arch=platform["architecture"]
    if arch not in {"amd64","arm64"} or arch in platforms:raise ValueError(platform)
    digest=descriptor["digest"]
    manifest=verified("manifests/"+digest,digest)
    config_digest=manifest["config"]["digest"]
    config=verified("blobs/"+config_digest,config_digest,"application/octet-stream")
    if (config["os"],config["architecture"])!=("linux",arch):raise ValueError(config_digest)
    platforms[arch]=manifest
    print(arch,digest,config_digest,len(manifest["layers"]),"layers",flush=True)
if set(platforms)!={"amd64","arm64"}:raise ValueError("Both native Linux platform manifests required")
if sys.argv[1:]==["--verify-only"]:sys.exit(0)
if sys.argv[1:]:raise ValueError("Expected --verify-only or no arguments")
entries={}
for idx,layer in enumerate(platforms["arm64"]["layers"]):
    sha=layer["digest"].removeprefix("sha256:")
    blob=g/sha
    if not blob.exists():
        with get(registry+"blobs/"+layer["digest"]) as src,blob.with_suffix(".partial").open("wb") as out:shutil.copyfileobj(src,out)
        with blob.with_suffix(".partial").open("rb") as f:assert hashlib.file_digest(f,"sha256").hexdigest()==sha
        blob.with_suffix(".partial").replace(blob)
    with blob.open("rb") as f:assert hashlib.file_digest(f,"sha256").hexdigest()==sha
    tar=g/(str(idx)+".tar")
    with gzip.open(blob,"rb") as src,tar.open("wb") as out:shutil.copyfileobj(src,out)
    with tarfile.open(tar,mode="r:") as archive:
        updates={}
        for m in archive:
            path=PurePosixPath(m.name)
            assert not path.is_absolute() and ".." not in path.parts
            if str(path)==".":continue
            if path.name.startswith(".wh."):
                old=path.parent if path.name==".wh..wh..opq" else path.with_name(path.name[4:])
                entries={k:v for k,v in entries.items() if not (old in k.parents or k==old and path.name!=".wh..wh..opq")}
            else:updates[path]=(m,tar)
        entries.update(updates)
    print("verified layer",idx+1,flush=True)
files={}
for name,(m,tar) in entries.items():
    if m.isreg():files[name]=(m,tar)
def content(path,m,tar):
    if m.islnk():
        m,tar=files[PurePosixPath(m.linkname)]
    if m.issym():return io.BytesIO(m.linkname.encode()),len(m.linkname.encode())
    if not m.isreg():return io.BytesIO(),0
    f=tar.open("rb");f.seek(m.offset_data);return f,m.size
outpath=g/"rootfs.cpio.gz"
with gzip.open(outpath.with_suffix(".partial"),"wb",compresslevel=2) as out:
    pos=0
    def output(data):
        global pos
        out.write(data);pos+=len(data)
    def entry(number,name,mode,uid,gid,size,source,nlinks=1):
        name=name.encode()+b"\x00"
        header=(number,mode,uid,gid,nlinks,0,size,0,0,0,0,len(name),0)
        output(b"070701"+b"".join(("%08x"%x).encode() for x in header)+name);output(bytes(-pos%4))
        remaining=size
        while remaining:
            chunk=source.read(min(remaining,1048576));assert chunk
            output(chunk);remaining-=len(chunk)
        output(bytes(-pos%4))
    entry(1,"oci-root",stat.S_IFDIR|0o755,0,0,0,io.BytesIO())
    groups={}
    for path,(m,tar) in entries.items():
        key=PurePosixPath(m.linkname) if m.islnk() else path
        groups.setdefault(key,[]).append(path)
    for i,(path,(m,tar)) in enumerate(sorted(entries.items(),key=lambda v:(0 if v[1][0].isdir() else 2 if v[1][0].issym() else 1,len(v[0].parts),str(v[0]))),2):
        if m.islnk():continue
        kind=stat.S_IFREG if m.isreg() else stat.S_IFDIR if m.isdir() else stat.S_IFLNK if m.issym() else 0
        if not kind:continue
        names=groups[path]
        for alias in names[:-1]:entry(i,"oci-root/"+str(alias),kind|m.mode,m.uid,m.gid,0,io.BytesIO(),len(names))
        f,n=content(path,m,tar)
        with f:entry(i,"oci-root/"+str(names[-1]),kind|m.mode,m.uid,m.gid,n,f,len(names))
    entry(len(entries)+2,"TRAILER!!!",0,0,0,0,io.BytesIO())
outpath.with_suffix(".partial").replace(outpath)
print("devcontainer rootfs",len(entries),outpath.stat().st_size,flush=True)
