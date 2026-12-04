"""🐧 Acquire verified guest boot media and the signed macOS virtualizer."""
from pathlib import Path
import struct,os,json,hashlib,tarfile,urllib.request,gzip,shutil,lzma
from concurrent.futures import ThreadPoolExecutor
ticket=Path(__file__).resolve().parent
store=ticket/"🗑️generated"/"linux-guest"
store.mkdir(exist_ok=True)
def get(url):
    return urllib.request.urlopen(urllib.request.Request(url,headers={"User-Agent":"semio-repo-verification"}),timeout=120)
def download(url,digest,path):
    if path.exists() and hashlib.file_digest(path.open("rb"),"sha256").hexdigest()==digest:return
    with get(url) as src,path.with_suffix(".partial").open("wb") as target:shutil.copyfileobj(src,target)
    partial=path.with_suffix(".partial")
    with partial.open("rb") as f:assert hashlib.file_digest(f,"sha256").hexdigest()==digest,url
    partial.replace(path)
def virtualizer():
    with get("https://api.github.com/repos/crc-org/vfkit/releases/latest") as response:release=json.load(response)
    asset=next(a for a in release["assets"] if a["name"]=="vfkit")
    path=store/"vfkit"
    download(asset["browser_download_url"],asset["digest"].removeprefix("sha256:"),path)
    path.chmod(0o755)
    print("vfkit",release["tag_name"],flush=True)
def kernel():
    base="https://dl-cdn.alpinelinux.org/alpine/latest-stable/releases/aarch64/"
    with get(base+"latest-releases.yaml") as r:rows=r.read().decode().splitlines()
    i=next(i for i,s in enumerate(rows) if s.strip()=="flavor: alpine-netboot")
    group={}
    for s in rows[i:]:
        if s.startswith("-"):break
        k,sep,v=s.strip().partition(": ")
        if sep:group[k]=v
    filename=group["file"]; path=store/filename
    with get(base+filename+".sha256") as r:digest=r.read().decode().split()[0]
    download(base+filename,digest,path)
    with tarfile.open(path,"r:gz") as archive:
        for name,dest in [("boot/vmlinuz-virt","Image"),("boot/initramfs-virt","initramfs")]:
            member=next(m for m in archive if m.name.lstrip("./")==name)
            with archive.extractfile(member) as f:data=f.read()
            if dest=="Image":
                if data[:8]==b"MZ\0\0zimg":
                    offset,length=struct.unpack_from("<II",data,8)
                    assert offset+length<=len(data)
                    data=data[offset:offset+length]
                if data.startswith(b"\x1f\x8b"):data=gzip.decompress(data)
                if data.startswith(b"\xfd7zXZ"):data=lzma.decompress(data)
                assert data[56:60]==b"ARMd",(len(data),data[:8])
            (store/dest).write_bytes(data)
    print("Alpine",filename,digest,flush=True)
with ThreadPoolExecutor(max_workers=2) as pool:list(pool.map(lambda f:f(),[virtualizer,kernel]))
