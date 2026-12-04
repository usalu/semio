"""📦 Mirror signed Ubuntu indexes and the configured Dockerfile install list for offline apt verification."""
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
import re
import urllib.request

ticket=Path(__file__).resolve().parent
repo=next(p for p in ticket.parents if (p/'.devcontainer/Dockerfile').is_file())
dest=ticket/'🗑️generated/devcontainer-apt'
dest.mkdir(exist_ok=True)
base='https://ports.ubuntu.com/ubuntu-ports/'
def download(path,max_bytes):
    with urllib.request.urlopen(base+path,timeout=70) as stream:
        data=stream.read(max_bytes+1)
    if len(data)>max_bytes:raise ValueError(path)
    return data
def write(path,data):
    target=dest/path
    target.parent.mkdir(parents=True,exist_ok=True)
    target.write_bytes(data)
def suite(name):
    prefix='dists/'+name+'/'
    release=download(prefix+'InRelease',1<<20)
    write(prefix+'InRelease',release)
    sums=release.decode().split('\nSHA256:\n',1)[1]
    count=0
    for component in ('main','universe','multiverse','restricted'):
        path=component+'/binary-arm64/Packages.xz'
        match=re.search(r'^ ([a-f0-9]{64})\s+(\d+) '+re.escape(path)+r'$',sums,re.M)
        if not match:raise ValueError((name,path))
        digest,rawsize=match.groups()
        data=download(prefix+path,int(rawsize))
        assert len(data)==int(rawsize) and sha256(data).hexdigest()==digest
        write(prefix+path,data)
        write(prefix+component+'/binary-arm64/by-hash/SHA256/'+digest,data)
        count+=len(data)
    return (name,count)
with ThreadPoolExecutor(max_workers=3) as pool:
    print(list(pool.map(suite,['noble','noble-updates','noble-security'])))
docker=(repo/'.devcontainer/Dockerfile').read_text().replace(chr(92)+'\n',' ')
packages=re.search(r'apt-get (?:-o Acquire::Retries=\d+ )?install -y --no-install-recommends\s+(.*?)\s+&& apt-get clean',docker,re.S)
names=packages.group(1).split()
assert all(re.fullmatch(r'[a-z0-9][a-z0-9+.-]*',p) for p in names)
write('packages.txt',('\n'.join(names)+'\n').encode())
print(len(names),'Dockerfile packages')
