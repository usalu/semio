import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
const g=join(import.meta.dirname,"🗑️generated"),transpiler=new Bun.Transpiler({loader:"ts"});
async function moduleAt(stage:string){const d=join(g,stage),r=JSON.parse(readFileSync(join(d,"review.json"),"utf8")),code=readFileSync(join(d,r.changes[0].after),"utf8");return import("data:text/javascript;base64,"+Buffer.from(transpiler.transformSync(code)).toString("base64"))}
const {createTsCloseEndpointV1}=await moduleAt("bim-worker-replacement-lease-stage");
const {createReplacementCandidateCustodyV1}=await moduleAt("bim-worker-replacement-candidate-copy-stage");
const {createReplacementPreparationV1}=await moduleAt("bim-worker-replacement-preparation-state-stage");
const d=join(g,"bim-worker-replacement-dispatch-state-stage"),r=JSON.parse(readFileSync(join(d,"review.json"),"utf8")),src=readFileSync(join(d,r.changes[0].after),"utf8");
const cdir=join(g,"bim-worker-replacement-construct-stage"),cr=JSON.parse(readFileSync(join(cdir,"review.json"),"utf8")),ct=readFileSync(join(cdir,cr.changes[0].after),"utf8"),ca=ct.indexOf("export function createUninstalledArtifactV1("),cb=ct.indexOf("\nexport function openArtifact(",ca);
const cbody=transpiler.transformSync(ct.slice(ca,cb).replace("export function","function"));
const start=src.indexOf("const REPLACEMENT_PREPARATION_ENABLED_V1"),stop=src.indexOf("function validDocumentOpeningAttemptId",start),a=src.indexOf("function dispatchBackboneWorkerRequest"),b=src.indexOf("\nfunction isBackboneWorkerWireMessage",a);
if([start,stop,a,b].some(x=>x<0))throw Error("actual router boundary drift");
function fixture(enabled:boolean,ownerKind="typescript",targetScope?:{spaceId:string;documentId:string}){
 const old="00000000-0000-4000-8000-000000000001",next="00000000-0000-4000-8000-000000000002",req="00000000-0000-4000-8000-000000000003";
 const scope={kind:"hub",spaceId:targetScope?.spaceId??"s",documentId:targetScope?.documentId??"d"},runtimeKey="hub:"+scope.spaceId+":"+scope.documentId,owner={owner:ownerKind,documentId:scope.documentId,clientInstanceId:old,spaceId:scope.spaceId},state={openClientInstanceId:old,runtimeKey},owners=new Map([[runtimeKey,owner]]),posts:any[]=[],sent:any[]=[],wait=Promise.withResolvers<boolean>();
 const channels:any[]=[];class Channel{closed=false;constructor(public name:string){channels.push(this)}close(){this.closed=true}}
 const makeCandidate=new Function("BroadcastChannel","documentRuntimeKeyForConfig","documentSharingKeyV1","newArtifactState",cbody+";return createUninstalledArtifactV1")(Channel,(x:any)=>x.bindings.some((v:any)=>v.kind==="hub")?"hub:"+x.bindings.find((v:any)=>v.kind==="hub").spaceId+":"+x.documentId:"local:"+x.documentId,()=>"sharing",(config:any,runtimeKey:string,channel:any,client:string)=>({config,runtimeKey,channel,openClientInstanceId:client,closed:false,docAbort:new AbortController()}));
 const close=createTsCloseEndpointV1({lookup:()=>state,client:(s:any)=>s.openClientInstanceId,settle:()=>wait.promise,close:()=>{throw Error("unexpected close")},post:(x:any)=>posts.push(x)});
 const docKey=(x:any)=>x.kind==="hub"?"hub:"+x.spaceId+":"+x.documentId:"local:"+x.documentId;
 const keyConfig=(x:any)=>x.bindings.some((v:any)=>v.kind==="hub")?"hub:"+x.bindings.find((v:any)=>v.kind==="hub").spaceId+":"+x.documentId:"local:"+x.documentId;
 const encode=(x:any)=>new TextEncoder().encode(JSON.stringify(x)),decode=(x:Uint8Array)=>JSON.parse(new TextDecoder().decode(x));
 const setup=src.slice(start,stop).replace("const REPLACEMENT_PREPARATION_ENABLED_V1 = false","const REPLACEMENT_PREPARATION_ENABLED_V1 = "+enabled);
 const compiled=transpiler.transformSync(setup+"\n"+src.slice(a,b)+"\nreturn {dispatchBackboneWorkerRequest,replacementScopesV1}");
 const factory=new Function("createReplacementCandidateCustodyV1","createReplacementPreparationV1","createUninstalledArtifactV1","decodeBackboneWorkerRequest","encodeBackboneWorkerRequest","documentRuntimeKeyForConfig","documentRuntimeKeyV1","documentExecutionOwners","artifactState","closeEndpoint","post","handleTsRequest","hubBinding","validDocumentOpeningAttemptId","ownedDocumentRuntimeKey",compiled);
 const built=factory(createReplacementCandidateCustodyV1,createReplacementPreparationV1,makeCandidate,decode,encode,keyConfig,docKey,owners,()=>state,close,(x:any)=>posts.push(x),(x:any)=>sent.push(x),(x:any)=>x.bindings.find((v:any)=>v.kind==="hub")??null,()=>true,(documentId:string,spaceId?:string)=>spaceId?"hub:"+spaceId+":"+documentId:"local:"+documentId);
 const candidate={kind:"open",clientInstanceId:next,documentId:scope.documentId,bindings:[{kind:"hub",spaceId:scope.spaceId}]},base={scope,previousClientId:old,candidateClientId:next,requestId:req};
 return {...built,close,state,wait,posts,sent,owners,candidate,base,channels};
}
test("actual staged router stays disabled",()=>{
 const f=fixture(false);f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null,(x:any)=>f.sent.push(x));
 expect(f.posts).toEqual([{kind:"replacementReceipt",...f.base,status:"rejected"}]);expect(f.close.admit(f.state,()=>{})).toBe(true);expect(f.sent).toEqual([]);
});
test("actual router private prepare awaits settlement, guards opens, and exact abort releases",async()=>{
 const f=fixture(true);f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null,(x:any)=>f.sent.push(x));
 expect(f.posts).toEqual([]);expect(f.close.admit(f.state,()=>{})).toBe(false);expect(f.channels.length).toBe(1);expect(f.channels[0].closed).toBe(false);
 f.dispatchBackboneWorkerRequest({kind:"open",...f.candidate},null,(x:any)=>f.sent.push(x));expect(f.sent).toEqual([]);
 f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base,requestId:"different"},null);expect(f.posts.at(-1).status).toBe("stale");
 f.wait.resolve(true);for(let n=0;n<8;n++)await Promise.resolve();expect(f.posts.map(x=>x.status)).toEqual(["stale","prepared"]);expect(f.posts.at(-1).candidate).toBeUndefined();
 f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base},null);expect(f.posts.map(x=>x.status)).toEqual(["stale","prepared","aborted"]);expect(f.close.admit(f.state,()=>{})).toBe(true);expect(f.channels[0].closed).toBe(true);expect(f.owners.get("hub:s:d")?.clientInstanceId).toBe(f.base.previousClientId);
});
test("Rust owner never obtains prepared",()=>{
 const f=fixture(true,"rust");f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);expect(f.posts.at(-1).status).toBe("rejected");expect(f.close.admit(f.state,()=>{})).toBe(true);
});

test("ordinary exact close aborts the private preparation before dispatching close",async()=>{
 const f=fixture(true);f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null,(x:any)=>f.sent.push(x));
 f.wait.resolve(true);for(let n=0;n<8;n++)await Promise.resolve();
 const close={kind:"close",documentId:"d",spaceId:"s",clientInstanceId:f.base.previousClientId};
 f.dispatchBackboneWorkerRequest(close,null,(x:any)=>f.sent.push(x));
 expect(f.posts.map(x=>x.status)).toEqual(["prepared","aborted"]);expect(f.sent).toEqual([close]);expect(f.close.admit(f.state,()=>{})).toBe(true);
});

test("a same-client artifact under another runtime key is rejected",()=>{
 const f=fixture(true);f.state.runtimeKey="hub:other:d";f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);
 expect(f.posts.map(x=>x.status)).toEqual(["rejected"]);expect(f.close.admit(f.state,()=>{})).toBe(true);
});

test("late mutation invalidates a prepared lease and discards its candidate",async()=>{
 const f=fixture(true);f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);f.wait.resolve(true);for(let n=0;n<8;n++)await Promise.resolve();
 f.close.invalidate(f.state);expect(f.posts.map(x=>x.status)).toEqual(["prepared","rejected"]);expect(f.replacementScopesV1.size).toBe(0);expect(f.close.admit(f.state,()=>{})).toBe(true);
 f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base},null);expect(f.posts.at(-1).status).toBe("stale");
});

test("canonical installed target reaches actual private prepare only after exact validation",async()=>{
 const receipt=JSON.parse(readFileSync(join(g,"bim-candidate-source-1625.json"),"utf8")),os=join(receipt.root,"🧰️framework/🛍️products/💻️os/🔨️modules");
 const authority=await import(join(os,"📇️directory/🧬️schema/🔏️document-open/🟦️.ts")),corpus=JSON.parse(readFileSync(join(os,"📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json"),"utf8"));
 const target=structuredClone(corpus.manifest);authority.parseDocumentExecutionTargetLeaseFieldsV1(target);
 const tdir=join(g,"bim-worker-replacement-target-stage"),tr=JSON.parse(readFileSync(join(tdir,"review.json"),"utf8")),get=(part:string)=>readFileSync(join(tdir,tr.changes.find((x:any)=>x.path.includes(part)).after),"utf8");
 const candidateUrl="data:text/javascript;base64,"+Buffer.from(transpiler.transformSync(get("📦️candidate/🟦️.ts"))).toString("base64"),wire=get("🔁️replacement/🟦️.ts").replace("./📦️candidate/🟦️.ts",candidateUrl),parsed=await import("data:text/javascript;base64,"+Buffer.from(transpiler.transformSync(wire)).toString("base64"));
 const f=fixture(true,"typescript",target.scope),candidate={...f.candidate,schema:"gis.map",actor:"actor",actorIdentityGrant:{maximumItems:1,maximumCopyBytes:1,maximumCapacityBytes:1,maximumReleaseBytes:1,maximumDepth:1},bindings:[{kind:"hub",baseUrl:"http://hub.test",spaceId:target.scope.spaceId,dataClass:"persistedShared",installedTarget:target}]};
 const request=parsed.parseReplacementWireV1({kind:"prepareReplacement",...f.base,candidate},authority.parseDocumentExecutionTargetLeaseFieldsV1);f.dispatchBackboneWorkerRequest(request,null);expect(f.posts).toEqual([]);f.wait.resolve(true);for(let n=0;n<8;n++)await Promise.resolve();expect(f.posts.map(x=>x.status)).toEqual(["prepared"]);f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base},null);expect(f.posts.at(-1).status).toBe("aborted");
});
