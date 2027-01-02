import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
const g=join(import.meta.dirname,"🗑️generated/bim-document-service-owner-stage"),review=JSON.parse(readFileSync(join(g,"review.json"),"utf8"));
const read=(part:string)=>readFileSync(join(g,review.changes.find((row:{path:string})=>row.path.includes(part)).after),"utf8");
const registry=read("💡️inference/🔌️service/🟦️.ts"),a=registry.indexOf("export class InstalledServiceRegistryV1"),b=registry.indexOf("\n/**",a);
const code=new Bun.Transpiler({loader:"ts"}).transformSync(registry.slice(a,b).replace("export class","class"));
const Registry=new Function("text",code+";return InstalledServiceRegistryV1")((v:string)=>v);
function driver(owner:string,fn?:()=>void){return {owner,serviceId:"service",dispatch(){},retire(){},sessionRetired(){},documentClosed(){},documentRebootstrapped(){},documentMounted(){},...(fn?{documentClosedExact:()=>{fn();return true}}:{})}}
test("exact closure refuses missing capability before any driver is called",()=>{const r=new Registry(),calls:string[]=[];r.install(driver("a",()=>calls.push("a")));r.install(driver("b"));expect(r.documentClosedExact({state:{}},()=>true)).toBe("unsupported");expect(calls).toEqual([])});
test("exact closure rejects roster ABA and stops before the next driver",()=>{const r=new Registry(),calls:string[]=[];let remove:()=>void;const first=driver("a",()=>{calls.push("a");remove();remove=r.install(first)});remove=r.install(first);expect(r.documentClosedExact({state:{}},()=>true)).toBe("stale");expect(calls).toEqual(["a"])});
test("exact closure detects revoked ownership and callback faults",()=>{for(const fail of [false,true]){const r=new Registry(),calls:string[]=[];let live=true;r.install(driver("a",()=>{calls.push("a");if(fail)throw Error("fault");live=false}));expect(r.documentClosedExact({state:{}},()=>live)).toBe(fail?"failed":"stale");expect(calls).toEqual(["a"])}});
test("exact complete uses the real registry and preserves ordinary close",()=>{const r=new Registry(),calls:string[]=[];const d=driver("a",()=>calls.push("exact"));d.documentClosed=()=>calls.push("ordinary");r.install(d);const context={state:{}};expect(r.documentClosedExact(context,()=>true)).toBe("quiescent");r.documentClosed("key");expect(calls).toEqual(["exact","ordinary"]);const db=new Database(":memory:");try{expect((db.query("SELECT ?1 AND ?2 AS complete").get(1,1) as any).complete).toBe(1)}finally{db.close()}});
const gis=read("🌍️gis/"),x=gis.indexOf("    documentClosedExact("),y=gis.indexOf("    documentRebootstrapped(",x);if(x<0||y<0)throw Error("GIS method boundary");
const method=new Bun.Transpiler({loader:"ts"}).transformSync("const driver={"+gis.slice(x,y)+"};export {driver}");
function gisDriver(state:any,close:(x:any)=>void,undo:(x:any)=>void){const code=method.replace("export { driver };","");return new Function("ctx","documentRuntimeKeyV1","closeInferencePort","retireInferenceApprovalUndo",code+";return driver")({state},(s:any)=>s.spaceId+":"+s.documentId,(_:any,epoch:number)=>close(epoch),(_:any,owner:any)=>undo(owner))}
test("GIS exact closure snapshots old objects and never retires reentrant successor",()=>{const old={scope:{spaceId:"s",documentId:"d"},clientInstanceId:"old",operationEpoch:1},undo={scope:old.scope,clientInstanceId:"old"},next={scope:old.scope,clientInstanceId:"new"},state={inferencePort:old,inferenceApprovalUndoOwner:undo},closed:any[]=[],retired:any[]=[];const d=gisDriver(state,(epoch)=>{closed.push(epoch);state.inferencePort=next as any;state.inferenceApprovalUndoOwner=next},(v)=>retired.push(v));d.documentClosedExact({state:{runtimeKey:"s:d",openClientInstanceId:"old"}});expect(closed).toEqual([1]);expect(retired).toEqual([]);expect(state.inferenceApprovalUndoOwner).toBe(next)});
test("GIS exact closure does not touch same-key newer client",()=>{const next={scope:{spaceId:"s",documentId:"d"},clientInstanceId:"new",operationEpoch:1},state={inferencePort:next,inferenceApprovalUndoOwner:next},calls:any[]=[],d=gisDriver(state,(x)=>calls.push(x),(x)=>calls.push(x));d.documentClosedExact({state:{runtimeKey:"s:d",openClientInstanceId:"old"}});expect(calls).toEqual([])});

test("registry does not claim quiescence while a driver is pending or asynchronous",()=>{
 for(const result of [false,Promise.resolve(true)]){const r=new Registry(),calls:string[]=[];const first=driver("a",()=>{});first.documentClosedExact=()=>result as any;r.install(first);expect(r.documentClosedExact({state:{}},()=>true)).toBe(result===false?"pending":"failed");expect(calls).toEqual([])}
});
test("GIS same-client reentrant work stays pending and is not retired from a stale snapshot",()=>{
 const old={scope:{spaceId:"s",documentId:"d"},clientInstanceId:"old",operationEpoch:1},undo={scope:old.scope,clientInstanceId:"old"},replacement={scope:old.scope,clientInstanceId:"old",operationEpoch:2},state={inferencePort:old,inferenceApprovalUndoOwner:undo},retired:any[]=[];
 const d=gisDriver(state,()=>{state.inferencePort=replacement;state.inferenceApprovalUndoOwner=replacement},(v)=>retired.push(v));expect(d.documentClosedExact({state:{runtimeKey:"s:d",openClientInstanceId:"old"}})).toBe(false);expect(retired).toEqual([]);expect(state.inferencePort).toBe(replacement);
});

const vectors=JSON.parse(readFileSync(join(import.meta.dirname,"bim-document-service-owner-vectors.json"),"utf8"));
for(const row of vectors)test("owner vector "+row.name,()=>{
 const r=new Registry(),d=driver("a",()=>{});if(!row.supported)delete d.documentClosedExact;else d.documentClosedExact=()=>row.driverResult;r.install(d);
 const db=new Database(":memory:");try{const expected=db.query("SELECT CASE WHEN NOT ?1 THEN 'stale' WHEN NOT ?2 THEN 'unsupported' WHEN NOT ?3 THEN 'pending' ELSE 'quiescent' END AS status").get(Number(row.current),Number(row.supported),Number(row.driverResult)) as {status:string};expect(expected.status).toBe(row.expected);expect(r.documentClosedExact({state:{}},()=>row.current)).toBe(expected.status)}finally{db.close()}
});

test("multiple exact-capable drivers fail closed before any callback",()=>{const r=new Registry(),calls:string[]=[];r.install(driver("a",()=>calls.push("a")));r.install(driver("b",()=>calls.push("b")));expect(r.documentClosedExact({state:{}},()=>true)).toBe("unsupported");expect(calls).toEqual([])});

test("a driver cannot replace its exact callback or identity during cleanup",()=>{
 for(const field of ["callback","owner"]){const r=new Registry();let first:any;first=driver("a",()=>{if(field==="callback")first.documentClosedExact=()=>true;else first.owner="changed"});r.install(first);expect(r.documentClosedExact({state:{}},()=>true)).toBe("stale")}
});

test("GIS exact closure executes the real frozen idle-port and undo retirements",()=>{
 const receipt=JSON.parse(readFileSync(join(import.meta.dirname,"🗑️generated/bim-candidate-source-1625.json"),"utf8")),root=join(receipt.root,"✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/💡️inference/👷️worker");
 const extract=(path:string,name:string,pin:string)=>{const s=readFileSync(join(root,path),"utf8");expect(Bun.SHA256.hash(s,"hex")).toBe(pin);const a=s.indexOf("function "+name+"("),b=s.indexOf("\n}",a)+2;expect(a).toBeGreaterThan(-1);expect(b).toBeGreaterThan(a);return s.slice(a,b)};
 const source=[extract("🔁️port-job-turns/📡️port-status-and-broker/🟦️.ts","retireInferencePort","c584b21582d5ed6f6ab9b2a288deb2d25cdeff7164c6e45e9c227855784287af"),extract("🎛️port-lifecycle-and-decisions/🟦️.ts","closeInferencePort","b8fd3bf2573fcb4f458045f729b1ae4e5749226884d7ebd4cd1c9afed3860c30"),extract("↩️approval-undo-owner/🟦️.ts","retireInferenceApprovalUndo","55e747610f0016632fc9ba048dd3db3ecaabd47b60ff40013705c2814b396764")].join("\n");
 const staged=gis.slice(x,y),compiled=new Bun.Transpiler({loader:"ts"}).transformSync(source+"\nfunction make(ctx){return {"+staged+"}}");
 const make=new Function("gisMapInferencePortTerminalV1","advanceInferencePort","driveInferencePort","cancelInferenceJob","approvalUndoStatus","documentRuntimeKeyV1",compiled+";return make")(()=>false,()=>{throw Error("unexpected")},()=>{throw Error("unexpected")},()=>{throw Error("unexpected")},()=>{},(s:any)=>s.spaceId+":"+s.documentId);
 const port={scope:{spaceId:"s",documentId:"d"},clientInstanceId:"old",operationEpoch:7,closed:false,closeRequested:false,pollTimer:null,status:{phase:"idle"},request:null,abort:new AbortController()},undo={scope:port.scope,clientInstanceId:"old",abort:new AbortController()},state={inferencePort:port,inferenceApprovalUndoOwner:undo},messages:any[]=[],driver=make({state,post:(value:any)=>messages.push(value)});
 expect(driver.documentClosedExact({state:{runtimeKey:"s:d",openClientInstanceId:"old"}})).toBe(true);expect(state.inferencePort).toBeNull();expect(state.inferenceApprovalUndoOwner).toBeNull();expect(port.abort.signal.aborted).toBe(true);expect(undo.abort.signal.aborted).toBe(true);expect(messages[0].kind).toBe("inference-port-closed");
});

test("a reentrant owner check cannot cause a stale callback to run",()=>{
 const r=new Registry(),calls:string[]=[];const first=driver("a",()=>calls.push("old"));r.install(first);let checks=0;
 const result=r.documentClosedExact({state:{}},()=>{if(++checks===3)first.documentClosedExact=()=>true;return true});expect(result).toBe("stale");expect(calls).toEqual([]);
});

test("exact retirement refuses accessor-backed driver identity without invoking it",()=>{
 const r=new Registry(),calls:string[]=[],first=driver("a",()=>calls.push("callback"));r.install(first);Object.defineProperty(first,"serviceId",{get(){calls.push("getter");return "service"}});
 expect(r.documentClosedExact({state:{}},()=>true)).toBe("unsupported");expect(calls).toEqual([]);
});
