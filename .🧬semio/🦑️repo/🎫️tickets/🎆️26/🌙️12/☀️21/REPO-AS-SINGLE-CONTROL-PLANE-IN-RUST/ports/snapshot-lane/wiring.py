"""Writes wiring.patch against the present tree: the worker dispatch of the CLI, its dependency and the client call of the TypeScript route. Reads only the tree."""
import difflib,pathlib,re
R=pathlib.Path('/Users/ueli/Documents/semio')
M='🧰️framework/🛍️products/🦑️repo/🔨️modules'
S=M+'/📚️library/🏗️build/📸️snapshot'
out=[]
def change(path,pairs):
    old=(R/path).read_text(); new=old
    for a,b in pairs:
        assert new.count(a)==1,(path,a,new.count(a)); new=new.replace(a,b)
    out.append(f'diff --git a/{path} b/{path}\n'+''.join(l if l.endswith('\n') else l+'\n\\ No newline at end of file\n' for l in difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),'a/'+path,'b/'+path)))
guard='    if original.len() == 1 && original[0].as_encoded_bytes().starts_with(b"--inventory-") {\n'
change(M+'/⌨️cli/🚪️entrypoint/🦀️.rs',[(guard,'''    if original.len() == 1 && original[0] == "--snapshot-advance-v1" {
        let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(2); };
        if let Some(code) = semio_framework_repo_snapshot_lane::worker::try_run(original, &stop) { std::process::exit(code); }
    }
'''+guard)])
line='semio-framework-repo-source-inventory = { path = "../../../📚️library/🏗️build/📸️snapshot/📋️inventory/📦️packages/🦀️rust" }\n'
tests='[[test]]\nname = "raw-verb-help"\n'
change(M+'/⌨️cli/📦️packages/🦀️rust/Cargo.toml',[(line,'semio-framework-repo-snapshot-lane = { path = "../../../📚️library/🏗️build/📸️snapshot/📦️packages/🦀️rust" }\n'+line),(tests,'[[test]]\nname = "native-startup"\npath = "../../🧪️tests/🚦️native-startup/🦀️.rs"\n\n'+tests)])
lock=(R/'Cargo.lock').read_text()
start=lock.index('name = "semio-framework-repo-cli"\n'); block=lock[start:lock.index('\n\n',start)]
change('Cargo.lock',[(block,block.replace(' "semio-framework-repo-source-inventory",\n',' "semio-framework-repo-snapshot-lane",\n "semio-framework-repo-source-inventory",\n'))])
old=' const advanceBase=(options:SnapshotAdvancePortsV1)=>profilePhaseV1("snapshot.base.advance",()=>snapshotAdvanceV1({root,base:request.base},options,limits));\n'
new=''' const native=async(options:SnapshotAdvancePortsV1):Promise<SnapshotAdvanceV1|undefined>=>{
  if(options.fresh===true||limits!==rules||[options.journal,options.feed,options.phase,options.beforeRound,options.afterCopy].some(seam=>seam!==undefined))return undefined;
  const started=now(),reply=await snapshotNativeAdvanceV1({checkout:root,base:request.base,named:[...options.extraPaths??[],...(options.extraDirectories??[]).map(path=>path+"/")]},options.signal);
  if(reply===undefined||"full" in reply)return undefined;
  const {generation,digest,files,changed,pending,lagSeconds,moved,walked}=reply;
  return {generation,digest,files,via:"journal",changed,rounds:1,consistent:moved.length===0,...moved.length?{moved}:{},seconds:Math.round((now()-started)/10)/100,lagSeconds,pending,witnessed:true,witness:walked?"scan":"feed",missed:0};
 };
 const advanceBase=(options:SnapshotAdvancePortsV1)=>profilePhaseV1("snapshot.base.advance",async()=>await native(options)??snapshotAdvanceV1({root,base:request.base},options,limits));
'''
imp='import {snapshotSealedDigestV1} from "../🧮️digest/🟦️.ts";\n'
change(S+'/⏩️advance/🟦️.ts',[(old,new),(imp,imp+'import {snapshotNativeAdvanceV1} from "../⏭️advance/🚪️worker/🟦️.ts";\n')])
(pathlib.Path(__file__).parent/'wiring.patch').write_text(''.join(out))
