"""🧩 Assemble the guarded Draw parent, prepared overlay, child and activation."""

import difflib
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import zipfile

ticket = Path(__file__).resolve().parent
generated = ticket/'🗑️generated'
framework = Path('🧰️framework')
repo = framework/'🛍️products/🦑️repo/🔨️modules/📚️library'
dev = repo/'🎛️commands/🛠️dev'
birth = dev/'🌱️birth'
land = repo/'🏗️build/🚉️land'
activation = framework/'🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared'
checkout = framework/'🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts'
routes = {
    'land':land/'🟦️.ts','land-schema':land/'🧬️schema/🔣️.json','checkout':checkout,
    'cut':dev/'📸️cut/🟦️.ts','driver':dev/'🎮️playground/📸️prepared/🟦️.ts',
    'birth':birth/'🟦️.ts','parent':dev/'🟦️.ts',
    'request':birth/'📨️playground-request/🟦️.ts','request-schema':birth/'🧬️schema/🔣️.json',
    'serve':dev/'🎮️playground/🟦️.ts',
    'activation':activation/'🟦️.ts','policy':activation/'🧬️held-policy.json',
}
if '--scope' in sys.argv:
    snapshot=max(Path('/Volumes/semio-store/v1/snapshots/g1-server').glob('*.json'))
    print(json.dumps({'snapshot':snapshot.stem,'paths':sorted(str(path) for path in routes.values())},ensure_ascii=False))
    raise SystemExit

def build(script,*args,body=None):
    """📥 Read one authored staged variant without materializing the live path."""
    return subprocess.check_output([sys.executable,str(ticket/script),*args],input=body,text=True)

def splice(source,old,new):
    """🪡 Apply one guarded integration site."""
    assert source.count(old)==1,old
    return source.replace(old,new,1)

def digest(source):
    """🔐 Hash a complete source body."""
    return hashlib.sha256(source).hexdigest()

def reconcile(local,peer,authored):
    """🧷 Apply only non-overlapping coordinator edits to the staged body."""
    if local==peer:
        return authored
    working=authored.splitlines(keepends=True)
    left=local.splitlines(keepends=True)
    right=peer.splitlines(keepends=True)
    for tag,a,b,c,d in difflib.SequenceMatcher(a=left,b=right,autojunk=False).get_opcodes():
        if tag=='equal':
            continue
        low=max(0,a-3)
        high=min(len(left),b+3)
        context=left[low:high]
        occurrences=[index for index in range(len(working)-len(context)+1) if working[index:index+len(context)]==context]
        assert len(occurrences)==1,('coordinator change overlaps guarded patch',left[a:b],right[c:d])
        at=occurrences[0]+a-low
        working[at:at+b-a]=right[c:d]
    return ''.join(working)

if __name__=='__main__':
    evidence=generated/'guarded-draw-driver-bases-dec12.zip'
    with zipfile.ZipFile(evidence) as observed:
        capture=json.loads(observed.read('manifest.json'))
        peers={path:row.get('sha256') for path,row in capture['entries'].items()}
        for event in sorted(capture['matches'],key=lambda item:item['hlc']):
            peers[event['path']]=event.get('sha256') if event['operation']=='put' else None
        assert set(capture['live'])==set(map(str,routes.values()))
        bodies={}
        for key,path in routes.items():
            peer=peers[str(path)]
            assert peer
            body=observed.read('peer/'+peer)
            assert digest(body)==peer
            bodies[key]=body.decode()
    locals={key:path.read_text() for key,path in routes.items()}
    for key,path in routes.items():
        assert digest(path.read_bytes())==capture['live'][str(path)],('local path changed after capture',path)
    candidates={
        'land':build('stage-land-generation-dec12.py',str(routes['land']),'--source'),
        'land-schema':build('stage-land-generation-dec12.py',str(routes['land']),'--schema'),
        'checkout':build('guarded-owner-all-patch.py','--source'),
        'cut':build('stage-guarded-child-dec12.py','--stdin','--source',body=build('guarded-driver-patch.py','--owner')),
        'driver':build('guarded-driver-patch.py','--driver'),
        'birth':build('guarded-dispatch-patch.py','--birth'),
        'parent':build('guarded-dispatch-patch.py','--dev'),
        'request':build('guarded-request-patch.py','--parser'),
        'request-schema':build('guarded-request-patch.py','--schema'),
        'serve':splice(locals['serve'],'  if (!request) throw refuseDevV1("failed","playground.usage-dev-playground-variant-react-wgpu-native");',
            '  if (!request) throw refuseDevV1("failed","playground.usage-dev-playground-variant-react-wgpu-native");\n  if(request.guardedStage)throw Error("Guarded playground requires its prepared parent");'),
        'activation':build('stage-guarded-draw-activation-dec12.py','--source'),
        'policy':build('stage-guarded-draw-activation-dec12.py','--policy'),
    }
    dormant='\n/** 🚧️ Refuses guarded execution until its prepared source and stage custody are connected. */'
    assert candidates['request'].count(dormant)==1
    candidates['request']=candidates['request'].split(dormant,1)[0].rstrip()+'\n'
    assert digest(bodies['request'].encode())=='6fe6f229ffa3da1c41cd96a536cfbd96bd52499144c91e058b96391217cc79fe'
    locals['request']=bodies['request']
    if locals['checkout']!=bodies['checkout']:
        assert digest(bodies['checkout'].encode())=='4221171f03b5df2170f05dc3dba03a24a8b1ffa9302bc804a2841b06344abd29'
        candidates['checkout']=build('stage-playground-pinned-generation-dec12.py','checkout','--peer')
        locals['checkout']=bodies['checkout']
    if locals['request-schema']!=bodies['request-schema']:
        older,newer=json.loads(locals['request-schema']),json.loads(bodies['request-schema'])
        old_protocol=older['$defs']['PlaygroundProtocol']['const']
        new_protocol=newer['$defs']['PlaygroundProtocol']['const']
        insert=''
        for key in ('sourceCutGisFlag','sourceCutGisDigestPrefix'):
            assert key not in old_protocol
            old_protocol[key]=new_protocol[key]
            insert+='        '+json.dumps(key)+': '+json.dumps(new_protocol[key])+',\n'
        assert older==newer
        marker='        "guardedStageFlag":'
        candidates['request-schema']=splice(candidates['request-schema'],marker,insert+marker)
        locals['request-schema']=bodies['request-schema']
    staged={key:reconcile(locals[key],bodies[key],candidate) for key,candidate in candidates.items()}
    if '--source' in sys.argv:
        sys.stdout.write(staged[sys.argv[sys.argv.index('--source')+1]])
    else:
        path=generated/'guarded-draw-driver-dec12.zip'
        with zipfile.ZipFile(path,'x',zipfile.ZIP_DEFLATED) as stage:
            stage.writestr('stage.json',json.dumps({'version':1,'id':'guarded-draw-driver-dec12','lane':'agent',
                'title':'Build and activate Draw from a pinned playground stage','bases':{str(path):peers[str(path)] for path in routes.values()},'deletes':[]},ensure_ascii=False))
            for key,source in staged.items():
                stage.writestr('tree/'+str(routes[key]),source)
        print(digest(path.read_bytes()))
