from contextlib import contextmanager
from difflib import SequenceMatcher
from hashlib import sha256
from io import BytesIO
from pathlib import Path, PurePosixPath
from zipfile import ZipFile, ZIP_DEFLATED
import json,re,sys
ticket=Path(sys.argv[1])
generated=ticket/'🗑️generated'
target=Path(sys.argv[2])
def digest(data):
    return sha256(data).hexdigest()

files={}
bases={}
layers=[]
inputs={}
workspace=Path.cwd()
stale_original={}
def validate_path(name):
    path=PurePosixPath(name)
    assert not path.is_absolute() and '..' not in path.parts and len(name)<=256, name

def read_live(name):
    path=workspace/name
    if path.is_file() and not path.is_symlink():return path.read_bytes()
    assert not path.exists(), name
    return None

def install(name,body,expected,result,layer):
    validate_path(name)
    assert digest(body)==result,(layer,name,'candidate',digest(body),result)
    old=files.get(name)
    if old is None:
        old=read_live(name)
        bases[name]=expected
    actual=digest(old) if old is not None else None
    assert actual==expected,(layer,name,'base',actual,expected)
    files[name]=body

def source(stage,folder,name):
    with ZipFile(folder/name) as z:
        assert z.testzip() is None
        stage(z)
    inputs[name]=digest((folder/name).read_bytes())

def starting(z):
    m=json.loads(z.read('stage.json'))
    v=json.loads(z.read('verification.json'))
    assert v['livePublication'] is False and v['nativeControlsEnabled'] is False and not m['deletes']
    for name,value in m['bases'].items():
        validate_path(name)
        body=z.read('tree/'+name)
        assert v['sha256'][name]==digest(body),name
        files[name]=body
        bases[name]=value
    assert set(m['bases'])==set(v['sha256'])
    layers.append({'name':'range-readiness','files':len(files)})

@contextmanager
def child(parent,label):
    manifest=json.loads(parent.read('manifest.json'))
    raw=parent.read(label)
    assert manifest[label]==digest(raw),label
    with ZipFile(BytesIO(raw)) as z:
        assert z.testzip() is None
        yield z

def layer(z,label,meta='manifest.json'):
    manifest=json.loads(z.read(meta))
    for raw,row in manifest.items():
        name=raw.removeprefix('tree/')
        if 'base_sha256' in row:
            expected,result=row['base_sha256'],row['candidate_sha256']
        elif 'baseSha256' in row:
            expected,result=row['baseSha256'],row['sha256']
        else:
            expected,result=row['base'],row['candidate']
        install(name,z.read('tree/'+name),expected,result,label)
    layers.append({'name':label,'files':len(manifest)})

def apply_patch(old, patch, name):
    lines=old.decode().splitlines(True)
    patch_lines=patch.decode().splitlines(True)
    assert patch_lines[0].removeprefix('--- a/').strip()==name and patch_lines[1].removeprefix('+++ b/').strip()==name
    result=[]
    cursor=0
    i=2
    while i<len(patch_lines):
        header=re.match(r'^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@', patch_lines[i])
        assert header,(name,patch_lines[i])
        start=int(header[1])-1
        assert cursor<=start<=len(lines)
        result+=lines[cursor:start]
        cursor=start
        take=give=0
        i+=1
        while i<len(patch_lines) and not patch_lines[i].startswith('@@'):
            line=patch_lines[i]
            if line[0] in ' -':
                assert cursor<len(lines) and lines[cursor]==line[1:],(name,cursor)
                cursor+=1
                take+=1
            if line[0] in ' +':
                result.append(line[1:])
                give+=1
            assert line[0] in ' +-'
            i+=1
        assert take==int(header[2] or 1) and give==int(header[4] or 1)
    result+=lines[cursor:]
    return ''.join(result).encode()

source(starting,generated,'draw-composed-readiness-stage-dec12.zip')
def cancellation(z):
    with child(z,'native-composed.zip') as native:layer(native,'native-export-cancellation')
    with child(z,'driver/browser-integrated.zip') as browser:layer(browser,'browser-export-cancellation')
    with child(z,'declaration.zip') as declaration:
        m=json.loads(declaration.read('manifest.json'))
        for source_name,row in m.items():
            install(row['path'],declaration.read(source_name),row['baseSha256'],row['sha256'],'export-declaration')
        layers.append({'name':'export-declaration','files':len(m)})
source(cancellation,generated,'draw-export-cancellation-composed-dec12.zip')

def held(z):
    with child(z,'deadline.zip') as deadline:layer(deadline,'browser-export-deadline')
    with child(z,'paid-prebirth.zip') as owned:
        m=json.loads(owned.read('base.json'))
        root=m['base']
        suburb=root.rsplit('/',1)[0]+'/'
        install(root,owned.read('tree/'+root),m['base_sha256'],m['candidate_sha256'],'paid-export-ownership')
        for filename in ['prebirth.rs','prebirth-tests.rs','prebirth-law.json']:
            path=suburb+filename
            body=owned.read('tree/'+path)
            if filename=='prebirth.rs':assert digest(body)==m['new_sha256']
            install(path,body,None,digest(body),'paid-export-ownership')
        layers.append({'name':'paid-export-ownership','files':4})
    with child(z,'native-scheduler-guard.zip') as scheduler:
        m=json.loads(scheduler.read('base.json'))
        for raw,row in m.items():
            name=raw.removeprefix('tree/')
            candidate=scheduler.read(raw)
            assert digest(candidate)==row['candidate_sha256']
            expected=row['base_sha256']
            if name.endswith('🔁️stall-witness-and-unit-advance/🦀️.rs'):
                current=files[name]
                assert digest(current)=='436db7a389a18f6d5e9103d7a05f5009faeef04837250803dfe4bb3a16be34b5'
                inherited=generated/'draw-composed-verification-stage-dec12.zip'
                with ZipFile(inherited) as prior: original=prior.read(raw)
                assert digest(original)==expected
                original_text=original.decode().splitlines(True)
                split=lambda changed: [(i,j,changed[a:b]) for op,i,j,a,b in SequenceMatcher(None,original_text,changed,autojunk=False).get_opcodes() if op!='equal']
                mine=split(candidate.decode().splitlines(True))
                theirs=split(current.decode().splitlines(True))
                for i,j,_ in mine:
                    for a,b,_ in theirs:assert j<a or b<i,(name,i,j,a,b)
                combined=list(original_text)
                for i,j,body in sorted(mine+theirs,reverse=True):combined[i:j]=body
                candidate=''.join(combined).encode()
                assert b'retire_mounted_candidate' in candidate and b'PREPARE_EXPORT_ACK_STORAGE' in candidate
                expected=digest(current)
                inputs[inherited.name]=digest(inherited.read_bytes())
            install(name,candidate,expected,digest(candidate),'native-export-scheduler')
        layers.append({'name':'native-export-scheduler','files':len(m)})
source(held,generated,'draw-export-held-completion-dec12.zip')

def observed(z):
    with child(z,'browser.zip') as browser:
        m=json.loads(browser.read('manifest.json'))
        for name,row in m.items():
            body=browser.read('tree/'+name)
            expected=row['baseSha256']
            assert digest(body)==row['sha256']
            if name=='🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts':
                old=read_live(name)
                current=files[name]
                assert digest(old)==expected and digest(current)=='241c40b6b0aa7502f7d6d1bd0aa655dc14f8dedffeb7d31a113a64495613a95d'
                assert body.startswith(old) and b'export function decodeTypedOperationDownloadOfferV1' in body[len(old):]
                body=current+body[len(old):]
                assert b'TYPED_OPERATION_LANE_QUERY_RESULT = 16' in body
                expected=digest(current)
            install(name,body,expected,digest(body),'browser-observed-download')
        layers.append({'name':'browser-observed-download','files':len(m)})
    with child(z,'native.zip') as native:layer(native,'native-observed-download','base.json')
    with child(z,'svg-bulk-evidence.zip') as svg:
        row=json.loads(svg.read('manifest.json'))
        directory=workspace/'.cache/svguri'
        m=json.loads((directory/'stage.json').read_text())
        for name,expected in m['bases'].items():
            body=(directory/'tree'/name).read_bytes()
            if name==row['path']:
                assert digest(body)==row['stageBaseSha256']
                body=apply_patch(body,svg.read('bulk.patch'),name)
                assert digest(body)==row['sha256']
            install(name,body,expected,digest(body),'svg-bulk-output')
        layers.append({'name':'svg-bulk-output','files':len(m['bases'])})
source(observed,generated,'draw-download-observed-dec12.zip')

def progress(z):
    m=json.loads(z.read('manifest.json'))
    name=m['path']
    original=z.read('coordinator-base.rs')
    progress=z.read('coordinator-candidate.rs')
    assert digest(original)==m['sha256']['coordinator-base.rs'] and digest(progress)==m['sha256']['coordinator-candidate.rs']
    current=files[name]
    assert digest(current)=='d96f37c3aca4922f9ee08f7cfea9d964c325b1fe0163edbf47a60e5e7c753ce2'
    left=original.decode().splitlines(True)
    def edits(data):
        lines=data.decode().splitlines(True)
        return [(i,j,lines[a:b]) for op,i,j,a,b in SequenceMatcher(None,left,lines,autojunk=False).get_opcodes() if op!='equal']
    mine,theirs=edits(progress),edits(current)
    assert len(mine)==3 and all(i==j for i,j,_ in mine)
    for i,j,_ in mine:
        for a,b,_ in theirs:assert j<a or b<i,(name,i,j,a,b)
    combined=list(left)
    for i,j,body in sorted(mine+theirs,reverse=True):combined[i:j]=body
    candidate=''.join(combined).encode()
    assert b'DrawingLayersRangeJobFactory::new' in candidate and b'operation_progress_scope' in candidate
    install(name,candidate,digest(current),digest(candidate),'coordinator-based-editor-progress')
    layers.append({'name':'coordinator-based-editor-progress','files':1})
source(progress,generated,'draw-progress-latest-coordinator-dec12.zip')
funding=ticket/'draw-output-queue-funding-dec12.patch'
frozen={
    '📤️producer/🦀️.rs':'650aed2f40d880231d6640a80a0c2194e3ee7d09efccbd2afc793954612efff5',
    '🧵️export/🦀️.rs':'81af734eeae6d5c93b3418412fd2147f14ac5592619a4c3eff1cd13b555ded49',
    '📤️producer/🧪️tests/🦀️.rs':'d37c9852876617b7d16ad2503a409a0ca39d070fbf1fa3ca200d367cd437ccba'
}
patch=funding.read_bytes()
for fragment in re.split(br'(?m)(?=^--- a/)',patch):
    if not fragment:continue
    name=fragment.decode().splitlines()[0].removeprefix('--- a/')
    key,=(suffix for suffix in frozen if name.endswith(suffix))
    old=files.get(name,read_live(name))
    assert old is not None
    changed=apply_patch(old,fragment,name)
    install(name,changed,frozen[key],digest(changed),'drawable-export-queue')
layers.append({'name':'drawable-export-queue','files':len(frozen)})
inputs[funding.name]=digest(patch)

for name,body in files.items():
    if name.endswith('📨️event-dispatch/🦀️.rs'):
        text=body.decode()
        for flag in ['OBSERVED_ACK_ENABLED','ORIGINAL_TREE_RANGE_CANCEL_ENABLED','OBSERVED_EXPORT_CANCEL_ACK_ENABLED','TYPED_EXPORT_CANCEL_ENABLED','OBSERVED_EXPORT_DOWNLOAD_ACK_ENABLED']:
            assert re.search(fr'const {flag}: bool\s*=\s*false\s*;',text),flag
    for line in body.splitlines() if name.endswith('.rs') else []:
        if b'EXPORT_DOWNLOAD_BACKING_ENABLED' in line and b'const ' in line:assert b'false;' in line,line

for name,expected in bases.items():
    raw=read_live(name)
    current=digest(raw) if raw is not None else None
    if current!=expected:stale_original[name]={'captured':expected,'live':current}

manifest={'version':1,'id':'draw-composed-export-range','lane':'agent','title':'Compose Draw Export and Range','bases':dict(sorted(bases.items())),'deletes':[]}
verification={'schemaVersion':1,'livePublication':False,'nativeControlsEnabled':False,'sha256':{name:digest(files[name]) for name in sorted(files)},
              'inputs':inputs,'layers':layers,'liveBaseDifferences':stale_original,'managedPrerequisites':['Verify coordinator and live base guards before materializing',
                 'Regenerate Cargo.lock through repo stage lock','Compile and verify the signed component with the native feature gates disabled before enabling']}
assert set(files)==set(bases)
with ZipFile(target,'x',ZIP_DEFLATED,compresslevel=9) as z:
    z.writestr('stage.json',json.dumps(manifest,ensure_ascii=False,indent=2))
    z.writestr('verification.json',json.dumps(verification,ensure_ascii=False,indent=2))
    for name in sorted(files):z.writestr('tree/'+name,files[name])
with ZipFile(target) as z:
    assert z.testzip() is None
    assert all(digest(z.read('tree/'+name))==value for name,value in verification['sha256'].items())
print(json.dumps({'files':len(files),'layers':layers,'changedLiveBases':len(stale_original),'sha256':digest(target.read_bytes()),'bytes':target.stat().st_size},ensure_ascii=False))
