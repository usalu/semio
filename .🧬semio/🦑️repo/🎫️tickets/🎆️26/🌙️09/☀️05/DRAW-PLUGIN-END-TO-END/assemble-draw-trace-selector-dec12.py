"""🧩 Assemble the guarded Draw hidden Trace selector stage without touching product files."""
from pathlib import Path
import hashlib,json,subprocess,sys,zipfile

ticket=Path(sys.argv[1])
scene=sys.argv[2]
names=Path(sys.argv[3])
g=ticket/'🗑️generated'
mount=scene+'/🧵️mounted'
selector=g/'trace-selector'
output=g/sys.argv[5]

def sha(data):
    return hashlib.sha256(data).hexdigest()

def one(data, before, after):
    assert data.count(before)==1, before
    return data.replace(before,after,1)

rows={}
def stage(path, body, expected=None, addition=False):
    live=Path(path)
    if addition:
        assert not live.exists(), path
        base=None
    else:
        base=sha(live.read_bytes())
        assert base==expected, (path,base,expected)
    rows[path]=(base,body)

raw=(selector/'selector.rs').read_text()
raw=one(raw,'use semio_framework_job::OriginalSourceBinding;','use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure};')
for method in ('retire_scratch','step'):
    start=raw.index('    pub'+('(crate)' if method=='retire_scratch' else '')+' fn '+method+'(')
    stop=raw.index('\n    ///',start)
    part=raw[start:stop]
    part=one(part,'-> Result<RetainedCloneProgress, ValueError>', '-> Result<RetainedCloneProgress, OriginalTurnFailure>')
    if method=='retire_scratch':
        part=one(part,'turn.result.map(|result| result.progress()).map_err(ValueError::from)','Ok(turn.result?.progress())')
    else:
        for msg in ("snapshot plan lost its exact lease","snapshot raster storage invalid"):
            part=one(part,f'Err(ValueError::invariant("{msg}"))',f'Err(ValueError::invariant("{msg}").into())')
    raw=raw[:start]+part+raw[stop:]
stage(mount+'/🖼️visible-raster-roots.rs',raw.encode(),'64a4e533802721477d2fcc04d00f4bc980e75f604f166206ef32c728999ab9a5')

names_expected=sys.argv[4]
name_body=names.read_bytes()
assert sha(name_body)==names_expected
for src,target in [('owner.rs','📋️owner.rs'),('preorder.rs','🌳️preorder.rs'),('dependencies.rs','🔗️dependencies.rs'),('graph.rs','🗺️graph.rs'),('compiler.rs','🧵️compiler.rs')]:
    stage(mount+'/🧭️raster-scope/'+target,(selector/src).read_bytes(),addition=True)
stage(mount+'/🧭️raster-scope/🔑️names.rs',name_body,addition=True)

session=(g/'trace-mounted/candidate-0.rs').read_text()
session=one(session,'if self.selector.is_some(){return Ok(fixed(2*',
    'if let Some(selector)=self.selector.as_ref(){if let Some(demand)=selector.scratch_close_demand(body)?{return Ok(demand)}return Ok(fixed(2*')
session=one(session,'if let Some(selector)=self.selector.as_mut(){let binding=self.binding;let extra=',
'''if let Some(selector)=self.selector.as_mut(){
   let binding=self.binding;
   if selector.scratch_close_demand(grant.maximum_copy_bytes)?.is_some(){
    let Some((answer,work))=cx.with_original_source_effect(grant,|_,effect|selector.retire_scratch(binding,effect))?else{return Ok(None)};
    cx.consume_work(work);
    cx.consume_retained(answer?)?;
    return Ok(None)
   }
   let extra=''')
stage(mount+'/📥️raster-session.rs',session.encode(),'a3f1690258a0920350b3be59bc1592a06609c3dab39558e1c6c5f61516061d65')
stage(mount+'/🗃️raster-cache/🦀️.rs',(g/'trace-mounted/candidate-1.rs').read_bytes(),
    '731e421fca6bb0d78d4b7cd0e6f0e215b3b5f626220bc039c67e8af1fa67a695')

with zipfile.ZipFile(g/'hidden-trace-prep-stage-v2.zip') as prep:
    metadata=json.loads(prep.read('stage.json'))
    for name in ('prepare.patch','regression.patch'):
        patch=prep.read(name)
        path=patch.splitlines()[0][4:].decode()
        live=Path(path).read_bytes()
        assert sha(live)==metadata['bases'][path],path
        candidate=subprocess.run(['/usr/bin/patch','-s','-r','/dev/null','-o','-',path],input=patch,capture_output=True,check=True).stdout
        assert sha(candidate)==prep.read(name+'.candidate-sha256').decode().strip(),path
        stage(path,candidate,metadata['bases'][path])

assert all(len(path)<=256 for path in rows)
manifest={'version':1,'id':'draw-hidden-trace-selector-dec12','lane':'agent','title':'Resolve Hidden Trace Raster Scope',
          'bases':{path:base for path,(base,_) in rows.items()},'deletes':[]}
with zipfile.ZipFile(output,'x',zipfile.ZIP_DEFLATED) as out:
    for path,(_,body) in rows.items():
        out.writestr('tree/'+path,body)
    out.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
    out.writestr('verification.json',json.dumps({
       'sha256':{path:sha(body) for path,(_,body) in rows.items()},
       'sharedPublication':False,
    },ensure_ascii=False))
with zipfile.ZipFile(output) as out: assert out.testzip() is None
print(len(rows),sha(output.read_bytes()),output)
