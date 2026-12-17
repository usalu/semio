"""🧪 Exercise actual staged Pack wire and quiet reconciliation branch."""
from pathlib import Path
from zipfile import ZipFile
import subprocess,tempfile,re
ticket=Path(__file__).resolve().parent;root=Path.cwd();g=ticket/"🗑️generated";stage=g/"wgpu-typed-download-signed-package-dec13.zip"
with tempfile.TemporaryDirectory(prefix="quiet-notice-",dir=g) as temp,ZipFile(stage) as z:
 out=Path(temp)
 subprocess.run(["repo","tools","exec","--light","python","--",str(ticket/"build-signed-quiet-notice-dec13.py"),str(out)],check=True)
 paths={"wire.ts":"🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts","publication.ts":"🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts","action.ts":"🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts"}
 for name in ("publication.ts","action.ts"): (out/name).write_bytes(z.read("tree/"+paths[name]))
 for name,origin in paths.items():
  p=out/name;s=p.read_text();base=(root/origin).parent
  def fix(match):
   spec=match.group(2)
   if not spec.startswith("."):return match.group(0)
   target=(base/spec).resolve()
   mapped=next((out/n for n,path in paths.items() if (root/path).resolve()==target),target)
   return match.group(1)+repr(str(mapped))
  s=re.sub(r'(from\s+)(["\'])([^"\']+)\2',lambda m:fix(type("M",(),{"group":lambda self,i: {0:m.group(0),1:m.group(1),2:m.group(3)}[i]})()),s)
  p.write_text(s)
 (out/"wire.test.ts").write_text((ticket/"signed-quiet-wire-dec13.test.ts").read_text())
 source=(out/"reconcile.ts").read_text();start=source.index("  async reconcileUiPatches(");end=source.index("  async driveTurnResult(",start);fragment=source[start:end]
 prefix='''const DOCUMENT_BROWSER_ACTOR_RENDER_TURN_LIMIT=8,BROWSER_ACTOR_ACTION_MUTATION_MAXIMUM=99;let log:string[]=[],packets:any[]=[];const post=(message:any)=>{log.push("post");packets.push(message)},encodeSignedTypedDownloadV1=()=>[1],wipeBrowserActorValue=()=>{},browserActorTurnResult=(v:any)=>v,browserActorRecord=(v:any)=>v,parseBrowserActorHistoryPatchBytesV1=()=>{},parseBrowserActorHostEffectBytesV1=()=>{},browserActorColdStatus=()=>({kind:"idle"});
class Reconciler {private readonly quietDownloadEmitted=new WeakSet<object>();session:any;hub:any;constructor(session:any,hub:any){this.session=session;this.hub=hub}captureUiPatch(){return null}awaitUiPatchResult(){throw Error("unused")}
'''
 suffix='''}
export function makeReconciler(stale=false,action=false){log=[];packets=[];const row={},rows=[row],session={lifetime:{},lease:{fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{surfaceId:"x"}})},artifact:{openClientInstanceId:"c"},generation:3n,typedDownloads:{pending:()=>rows}};let first=true;const hub={effects:{routeTurnEffects:async()=>{if(first){first=false;log.push("capture");return {mutations:0,jobs:[],acknowledgements:[{}],publications:0,refusals:[],hostEffects:action?[[99]]:[],historyPatches:[]}}return {mutations:0,jobs:[],acknowledgements:[],publications:0,refusals:[],hostEffects:[],historyPatches:[]}}},lanes:{driveSpawnedJobs:async()=>[],invokePoll:async()=>{log.push("ack");return {status:{tag:"idle"}}}}};const r=new Reconciler(session,hub);return {run:()=>r.reconcileUiPatches({status:{tag:"idle"}},{} as any,()=>{if(stale)throw Error("stale")},action?{frames:0,refusals:[],hostEffects:[],historyPatches:[]}:null),events:()=>log,packets:()=>packets,pending:()=>rows.length};}
'''
 (out/"reconcile-test.ts").write_text(prefix+fragment+suffix)
 (out/"emission.test.ts").write_text((ticket/"signed-quiet-emission-dec13.test.ts").read_text())
 subprocess.run(["repo","tools","exec","--light","bun","--","test","./wire.test.ts","./emission.test.ts"],cwd=out,check=True)
