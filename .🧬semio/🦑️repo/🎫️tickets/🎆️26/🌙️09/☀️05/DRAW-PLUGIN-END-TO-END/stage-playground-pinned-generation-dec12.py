"""🧵 Bind workspace-pinned land bytes to the held playground preparation path."""

import hashlib
import difflib
import json
from pathlib import Path
import subprocess
import sys
import zipfile

ticket = Path(__file__).resolve().parent
library = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library')
land = library/'🏗️build/🚉️land/🟦️.ts'
owner = library/'🎛️commands/🛠️dev/📸️cut/🟦️.ts'
checkout = Path('🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts')
bases = {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in (owner, checkout)}
assert list(bases.values()) == [
    'f1918f207907a1909c88b760a8424779352d359b86c9fc459008db6ec0793482',
    '15451271baa978cb63ed990f73334c2deba31afd07c09e4ac1fd6022238aef97',
]
def generated(script, *args):
    """📥 Read one candidate through its exact source generator."""
    return subprocess.check_output([sys.executable,str(ticket/script),*args],text=True)

playground = generated('playground-candidate-cargo-patch.py','--source')
playground = playground.replace('after:string|null;bytes:Uint8Array|null','after:string|null;executable:boolean;bytes:Uint8Array|null',1)
start = playground.index('/** 🧷️ Retains captured stage bytes')
end = playground.index('/** 📸️ Retains one observed checkout cut',start)
playground = playground[:start]+'''/** 🧷️ Retains one workspace-bound digest under the exact issued playground control. */
export async function withOwnedPlaygroundStageV1<T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],control:ResourceLeaseControl,stageRequest:Readonly<{root:string;directory:string;digest:string}>,body:(stage:GuardedStageTokenV1)=>Promise<T>):Promise<T>{
 requirePlaygroundCutRequestV1(workspace,invocation,argv);
 requireIssuedResourceControlInvocationV1(control,invocation);
 if(resolve(stageRequest.root)!==resolve(workspace)||!/^[a-f0-9]{64}$/u.test(stageRequest.digest))throw Error("Exact stage workspace and pinned generation required");
 return withIssuedResourceOperationV1(control,async()=>{
  const {landStageGenerationV1}=await import("../../../🏗️build/🚉️land/🟦️.ts");
  checkResourceLeaseControl(control);
  const {edits}=landStageGenerationV1(workspace,stageRequest.directory,stageRequest.digest);
  checkResourceLeaseControl(control);
  const token=Object.freeze({version:1 as const});
  heldStages.set(token,{workspace:resolve(workspace),invocation,control,argv:Object.freeze([...argv]),entries:edits});
  try{requireOwnedPlaygroundStageV1(workspace,invocation,argv,control,token);return await body(token);}
  finally{heldStages.delete(token);}
 });
}

'''+playground[end:]
start = playground.index(' const edits=await Promise.all(staged.entries')
end = playground.index('\n const excluded=',start)
playground = playground[:start]+' const edits=staged.entries;'+playground[end:]
assert 'withStageOverlayV1' not in playground
schema = land.parent/'🧬️schema/🔣️.json'
replacements = {
    'playground': (owner,playground),
    'checkout': (checkout,generated('guarded-owner-all-patch.py','--source')),
    'land': (land,generated('stage-land-generation-dec12.py',str(land),'--source')),
    'schema': (schema,generated('stage-land-generation-dec12.py',str(land),'--schema')),
}
if len(sys.argv)>1:
    options = [arg for arg in sys.argv[1:] if arg!='--peer']
else:
    options = []
if '--peer' in sys.argv:
    observed = ticket/'🗑️generated/playground-pinned-generation-bases.zip'
    with zipfile.ZipFile(observed) as scope:
        manifest = json.loads(scope.read('manifest.json'))
        peer = {path: entry.get('sha256') for path,entry in manifest['entries'].items()}
        for event in sorted(manifest['matches'],key=lambda event:event['hlc']):
            peer[event['path']] = event.get('sha256') if event['operation']=='put' else None
        sha = peer[str(checkout)]
        assert sha=='4221171f03b5df2170f05dc3dba03a24a8b1ffa9302bc804a2841b06344abd29'
        coordinator = scope.read('peer/'+sha)
        assert hashlib.sha256(coordinator).hexdigest()==sha
        for path,_ in replacements.values():
            if path!=checkout:
                assert peer[str(path)]==hashlib.sha256(path.read_bytes()).hexdigest()
    local = checkout.read_text().splitlines(keepends=True)
    selected = coordinator.decode().splitlines(keepends=True)
    changes = [(a,b,c,d) for tag,a,b,c,d in difflib.SequenceMatcher(a=local,b=selected,autojunk=False).get_opcodes() if tag!='equal']
    assert len(changes)==2 and all(b-a==d-c==1 for a,b,c,d in changes)
    candidate = replacements['checkout'][1]
    for a,b,c,d in changes:
        assert candidate.count(local[a])==1
        candidate = candidate.replace(local[a],selected[c],1)
    replacements['checkout'] = (checkout,candidate)
if options:
    sys.stdout.write(replacements[options[0]][1])
else:
    for path,_ in replacements.values():
        bases[str(path)] = hashlib.sha256(path.read_bytes()).hexdigest()
    if '--peer' in sys.argv:
        bases[str(checkout)] = sha
    name = 'playground-pinned-generation-peer-dec12.zip' if '--peer' in sys.argv else 'playground-pinned-generation-dec12.zip'
    path = ticket/'🗑️generated'/name
    with zipfile.ZipFile(path,'x',zipfile.ZIP_DEFLATED) as bundle:
        bundle.writestr('stage.json',json.dumps({'version':1,'id':'playground-pinned-generation-dec12','lane':'agent',
            'title':'Bind pinned stage bytes to a held playground cut','bases':bases,'deletes':[]},ensure_ascii=False))
        for path,body in replacements.values():
            bundle.writestr('tree/'+str(path),body)
