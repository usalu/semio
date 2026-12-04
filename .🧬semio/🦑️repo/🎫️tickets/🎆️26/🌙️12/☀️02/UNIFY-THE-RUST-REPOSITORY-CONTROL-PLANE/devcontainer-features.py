"""📦 Resolve the configured devcontainer features and verify their OCI layers and metadata."""
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
import io
import json
import tarfile
import urllib.parse
import urllib.request

ticket=Path(__file__).resolve().parent
root=next(p for p in ticket.parents if (p/'.devcontainer/devcontainer.json').is_file())
dest=ticket/'🗑️generated/devcontainer-features'
dest.mkdir(exist_ok=True)
features=json.loads((root/'.devcontainer/devcontainer.json').read_bytes())['features']
def fetch(url,headers,max_bytes):
    with urllib.request.urlopen(urllib.request.Request(url,headers=headers),timeout=30) as resp:
        data=resp.read(max_bytes+1)
    if len(data)>max_bytes:raise ValueError("unbounded OCI response")
    return data
def manifest(ref):
    host,rest=ref.split('/',1)
    owner,tag=rest.rsplit(':',1) if ':' in rest else (rest,'latest')
    assert host=='ghcr.io'
    qs=urllib.parse.urlencode({'scope':'repository:'+owner+':pull','service':host})
    token=json.loads(fetch('https://'+host+'/token?'+qs,{},1<<20))['token']
    headers={'Authorization':'Bearer '+token,'Accept':'application/vnd.oci.image.manifest.v1+json, application/vnd.oci.image.index.v1+json, application/vnd.docker.distribution.manifest.v2+json'}
    base='https://'+host+'/v2/'+owner+'/'
    wire=fetch(base+'manifests/'+tag,headers,1<<20)
    doc=json.loads(wire); layers=doc['layers']
    feature=None
    for layer in layers:
        size=layer['size'];digest=layer['digest'].removeprefix('sha256:')
        assert size<=10<<20 and len(digest)==64
        data=fetch(base+'blobs/sha256:'+digest,headers,size)
        assert len(data)==size and sha256(data).hexdigest()==digest
        with tarfile.open(fileobj=io.BytesIO(data),mode='r:*') as archive:
            entries={p.name.lstrip('./'):p for p in archive.getmembers() if p.isfile()}
            if 'devcontainer-feature.json' in entries:
                feature=json.load(archive.extractfile(entries['devcontainer-feature.json']))
                assert 'install.sh' in entries
    if feature is None:raise ValueError('missing feature metadata')
    return {'ref':ref,'digest':'sha256:'+sha256(wire).hexdigest(),'id':feature['id'],'version':feature['version'],'dependsOn':feature.get('dependsOn',{}),'options':feature.get('options',{})}
def check(ref):
    try:return manifest(ref)
    except Exception as exc:return {'ref':ref,'error':str(exc)}
pending=set(features); results={}
with ThreadPoolExecutor(max_workers=4) as pool:
    while pending:
        for record in pool.map(check,sorted(pending)):results[record['ref']]=record
        pending={key for r in results.values() for key in r.get('dependsOn',{}) if key.startswith('ghcr.io/')} - results.keys()
for ref,args in features.items():
    record=results[ref]
    if 'error' not in record:
        unknown=set(args)-set(record['options'])
        if unknown:record['error']='undeclared options '+str(sorted(unknown))
        if record['id']=='rust' and args.get('version')=='none':
            choices=record['options']['components']['proposals']
            if 'none' not in choices or args.get('components')!='none':
                record['error']='Rust components must be explicitly delegated to the pinned workspace bootstrap'
(dest/'registry.json').write_text(json.dumps(results,indent=2))
for r in results.values():print(r['ref'],r.get('error',r.get('version')))
assert all('error' not in r for r in results.values())
