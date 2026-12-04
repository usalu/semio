"""🔧 Verify the disposable guest's OCI runtime and configured Node distribution."""
import hashlib,json,os,re,shutil,tarfile,urllib.request
from pathlib import Path
ticket=Path(__file__).resolve().parent
checkout=next(p for p in ticket.parents if (p/'.devcontainer/Dockerfile').is_file())
dest=ticket/'🗑️generated/devcontainer-base'
def verified(url,sha,target):
    if target.exists() and hashlib.sha256(target.read_bytes()).hexdigest()==sha:return
    request=urllib.request.Request(url,headers={'Accept':'application/octet-stream','User-Agent':'repo-verification'})
    with urllib.request.urlopen(request,timeout=120) as response,target.with_suffix('.partial').open('wb') as out:shutil.copyfileobj(response,out)
    assert hashlib.sha256(target.with_suffix('.partial').read_bytes()).hexdigest()==sha
    target.with_suffix('.partial').replace(target)
dockerfile=(checkout/'.devcontainer/Dockerfile').read_text()
version=re.search(r'^ARG NODE_VERSION=(\S+)',dockerfile,re.M)[1]
sha=re.search(r'arm64\) node_archive="arm64"; node_sha="([a-f0-9]{64})"',dockerfile)[1]
name=f'node-v{version}-linux-arm64'
archive=dest/'node.tar.xz'
verified('https://nodejs.org/dist/v'+version+'/'+name+'.tar.xz',sha,archive)
with tarfile.open(archive) as tar,(dest/'node').open('wb') as out:shutil.copyfileobj(tar.extractfile(name+'/bin/node'),out)
runc=dest/'runc'
sha='604f08e0fabd63a58853210cee48f1edd16aa79bbef15a1a7d8f07f9f4fe2f72'
if not runc.exists() or hashlib.sha256(runc.read_bytes()).hexdigest()!=sha:
    with urllib.request.urlopen('https://api.github.com/repos/opencontainers/runc/releases/tags/v1.6.0',timeout=30) as f:release=json.load(f)
    asset=next(a for a in release['assets'] if a['name']=='runc.arm64')
    assert asset['digest']=='sha256:'+sha
    verified(asset['url'],sha,runc)
print(version,sha)
