"""🪟 Fetch and verify the hosted Windows LLVM linker distribution."""
import urllib.request,json,hashlib,tarfile,shutil
from pathlib import Path
t=Path(__file__).resolve().parent
store=t/"🗑️generated"/"windows-link"
store.mkdir(exist_ok=True)
with urllib.request.urlopen("https://api.github.com/repos/mstorsjo/llvm-mingw/releases/tags/20261202",timeout=15) as response:
    release=json.load(response)
asset=next(r for r in release["assets"] if r["name"]=="llvm-mingw-20261202-ucrt-macos-universal.tar.xz")
archive=store/asset["name"]
digest="cbf33e0d169989c45f250c01e22f6db85471def1c53474a9b408419de2f2e4fa"
assert asset["digest"]=="sha256:"+digest
if not archive.exists():
    with urllib.request.urlopen(asset["browser_download_url"],timeout=90) as src,archive.with_suffix(".partial").open("wb") as target:
        shutil.copyfileobj(src,target)
    archive.with_suffix(".partial").replace(archive)
with archive.open("rb") as f:assert hashlib.file_digest(f,"sha256").hexdigest()==digest
with tarfile.open(archive) as source:source.extractall(store,filter="data")
print("verified LLVM-MinGW compiler and sysroot",digest)
