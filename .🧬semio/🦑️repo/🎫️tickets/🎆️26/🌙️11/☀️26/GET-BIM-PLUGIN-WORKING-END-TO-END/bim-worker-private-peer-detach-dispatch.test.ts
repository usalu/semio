import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
const g=join(import.meta.dirname,"🗑️generated"),transpiler=new Bun.Transpiler({loader:"ts"});
async function moduleAt(stage:string){const d=join(g,stage),r=JSON.parse(readFileSync(join(d,"review.json"),"utf8")),code=readFileSync(join(d,r.changes[0].after),"utf8");return import("data:text/javascript;base64,"+Buffer.from(transpiler.transformSync(code)).toString("base64"))}
const {createTsCloseEndpointV1}=await moduleAt("bim-worker-replacement-lease-ready-stage");
const {createReplacementCandidateCustodyV1}=await moduleAt("bim-worker-replacement-candidate-copy-stage");
const {createReplacementPreparationV1}=await moduleAt("bim-worker-replacement-retirement-custody-stage");
const rg=join(g,"bim-registry-retirement-reservation-stage"),rr=JSON.parse(readFileSync(join(rg,"review.json"),"utf8")),rs=readFileSync(join(rg,rr.changes[0].after),"utf8"),ra=rs.indexOf("export class InstalledServiceRegistryV1"),rb=rs.indexOf("\n/**",ra),rjs=transpiler.transformSync(rs.slice(ra,rb).replace("export class","class"));
const Registry=new Function("text","boundedServicePayloadV1",rjs+";return InstalledServiceRegistryV1")((v:any)=>v,(v:any)=>v);
const gd=join(g,"bim-gis-retirement-reservation-stage"),gr=JSON.parse(readFileSync(join(gd,"review.json"),"utf8")),gs=readFileSync(join(gd,gr.changes[0].after),"utf8"),ga=gs.indexOf("export function createGisMapInferenceWorkerV1"),gjs=transpiler.transformSync(gs.slice(ga).replace("export function","function"));
const d=join(g,"bim-worker-replacement-retirement-dispatch-stage"),r=JSON.parse(readFileSync(join(d,"review.json"),"utf8")),src=readFileSync(join(d,r.changes[0].after),"utf8");
const cdir=join(g,"bim-worker-private-peer-detach-stage"),cr=JSON.parse(readFileSync(join(cdir,"review.json"),"utf8")),ct=readFileSync(join(cdir,cr.changes[0].after),"utf8"),ca=ct.indexOf("export function createUninstalledArtifactV1("),cb=ct.indexOf("\nexport function openArtifact(",ca);
const cp=ct.indexOf("export function listenToPeers(");if(cp<0)throw Error("peer boundary");
const cbody=transpiler.transformSync(ct.slice(ca,cb).replace("export function","function")+"\n"+ct.slice(cp).replace("export function","function"));
const start=src.indexOf("const REPLACEMENT_PREPARATION_ENABLED_V1"),stop=src.indexOf("function validDocumentOpeningAttemptId",start),a=src.indexOf("function dispatchBackboneWorkerRequest"),b=src.indexOf("\nfunction isBackboneWorkerWireMessage",a);
if([start,stop,a,b].some(x=>x<0))throw Error("actual router boundary drift");
function fixture(enabled:boolean,ownerKind="typescript",targetScope?:{spaceId:string;documentId:string},failListener=false,failDetach=false){
 const old="00000000-0000-4000-8000-000000000001",next="00000000-0000-4000-8000-000000000002",req="00000000-0000-4000-8000-000000000003";
 const scope={kind:"hub",spaceId:targetScope?.spaceId??"s",documentId:targetScope?.documentId??"d"},runtimeKey="hub:"+scope.spaceId+":"+scope.documentId,owner={owner:ownerKind,documentId:scope.documentId,clientInstanceId:old,spaceId:scope.spaceId},state={openClientInstanceId:old,runtimeKey,closed:false},owners=new Map([[runtimeKey,owner]]),posts:any[]=[],sent:any[]=[],wait=Promise.withResolvers<boolean>();
 const channels:any[]=[],peerCalls:string[]=[];class Channel{closed=false;handler:any=null;constructor(public name:string){channels.push(this)}set onmessage(v:any){if(failListener||(failDetach&&v===null))throw Error("listener failure");this.handler=v}get onmessage(){return this.handler}close(){this.closed=true}}
 const makeCandidate=new Function("BroadcastChannel","documentRuntimeKeyForConfig","documentSharingKeyV1","newArtifactState","localAtomicDocumentFrames","parseDocumentBackboneTransportMessage","hubBinding","emitEvent","foldRemoteConfigFacet",cbody+";return createUninstalledArtifactV1")(Channel,(x:any)=>x.bindings.some((v:any)=>v.kind==="hub")?"hub:"+x.bindings.find((v:any)=>v.kind==="hub").spaceId+":"+x.documentId:"local:"+x.documentId,()=>"sharing",(config:any,runtimeKey:string,channel:any,client:string)=>({config,runtimeKey,channel,openClientInstanceId:client,closed:false,docAbort:new AbortController()}),()=>{peerCalls.push("atomic");return Promise.resolve(null)},()=>{peerCalls.push("parse");return {envelopes:[]}},()=>null,(_:any,e:any)=>posts.push({publication:e}),()=>{peerCalls.push("fold");posts.push({publication:"fold"})});
 const close=createTsCloseEndpointV1({lookup:()=>state,client:(s:any)=>s.openClientInstanceId,settle:()=>wait.promise,close:()=>{throw Error("unexpected close")},post:(x:any)=>posts.push(x)});
 const docKey=(x:any)=>x.kind==="hub"?"hub:"+x.spaceId+":"+x.documentId:"local:"+x.documentId;
 const keyConfig=(x:any)=>x.bindings.some((v:any)=>v.kind==="hub")?"hub:"+x.bindings.find((v:any)=>v.kind==="hub").spaceId+":"+x.documentId:"local:"+x.documentId;
 const encode=(x:any)=>new TextEncoder().encode(JSON.stringify(x)),decode=(x:Uint8Array)=>JSON.parse(new TextDecoder().decode(x));
 const setup=src.slice(start,stop).replace("const REPLACEMENT_PREPARATION_ENABLED_V1 = false","const REPLACEMENT_PREPARATION_ENABLED_V1 = "+enabled);
 const compiled=transpiler.transformSync(setup+"\n"+src.slice(a,b)+"\nreturn {dispatchBackboneWorkerRequest,replacementScopesV1}");
 const gisState:any={inferencePort:null,inferenceApprovalUndoOwner:null},gisCalls:string[]=[],gisContext={state:gisState,post:()=>{}};
 const names=["createGisInferenceContext","openInferencePort","submitInferenceJob","pollInferenceJob","cancelInferenceJob","approveInferenceProposal","closeInferencePort","undoInferenceApproval","retireInferenceApprovalUndo","retireInferenceApprovalUndoForAuthority","terminateInferencePort","reissueInferenceApprovalUndoForRebootstrap","bindInferenceApprovalUndoToMountedPair","driveInferencePort","retainInferenceApprovalUndo"];
 const makeGis=new Function(...names,gjs+";return createGisMapInferenceWorkerV1")(...names.map((n,i)=>i===0?()=>gisContext:()=>gisCalls.push(n))),gis=makeGis({documentRuntimeKeyV1:(x:any)=>"hub:"+x.spaceId+":"+x.documentId}),registry=new Registry();registry.install(gis);
 const service={calls:0,allow:true,canCloseExact(f:()=>boolean){this.calls++;return this.allow&&registry.canCloseExact(f)},reserveDocumentRetirement(context:any,f:()=>boolean){return registry.reserveDocumentRetirement(context,f)}};
 const factory=new Function("documentServices","createReplacementCandidateCustodyV1","createReplacementPreparationV1","createUninstalledArtifactV1","decodeBackboneWorkerRequest","encodeBackboneWorkerRequest","documentRuntimeKeyForConfig","documentRuntimeKeyV1","documentExecutionOwners","artifactState","closeEndpoint","post","handleTsRequest","hubBinding","validDocumentOpeningAttemptId","ownedDocumentRuntimeKey",compiled);
 const built=factory(service,createReplacementCandidateCustodyV1,createReplacementPreparationV1,makeCandidate,decode,encode,keyConfig,docKey,owners,()=>state,close,(x:any)=>posts.push(x),(x:any)=>sent.push(x),(x:any)=>x.bindings.find((v:any)=>v.kind==="hub")??null,()=>true,(documentId:string,spaceId?:string)=>spaceId?"hub:"+spaceId+":"+documentId:"local:"+documentId);
 const candidate={kind:"open",clientInstanceId:next,documentId:scope.documentId,bindings:[{kind:"hub",spaceId:scope.spaceId}]},base={scope,previousClientId:old,candidateClientId:next,requestId:req};
 return {...built,close,state,wait,posts,sent,owners,candidate,base,channels,service,registry,gis,gisState,gisCalls,peerCalls};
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

test("real dispatcher performs read-only exact service preflight and never commits",async()=>{
 const f=fixture(true);const predecessor=f.owners.get("hub:s:d");
 f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);f.wait.resolve(true);for(let n=0;n<8;n++)await Promise.resolve();
 f.dispatchBackboneWorkerRequest({kind:"commitReplacement",...f.base},null);
 expect(f.posts.map(x=>x.status)).toEqual(["prepared","stale"]);expect(f.service.calls).toBe(1);expect(f.owners.get("hub:s:d")).toBe(predecessor);expect(f.state.closed).toBe(false);expect(f.channels[0].closed).toBe(false);
 f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base},null);expect(f.posts.at(-1).status).toBe("aborted");expect(f.channels[0].closed).toBe(true);expect(f.owners.get("hub:s:d")).toBe(predecessor);
});
test("unavailable service preflight preserves the predecessor",async()=>{
 const f=fixture(true);const predecessor=f.owners.get("hub:s:d");f.service.allow=false;
 f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);f.wait.resolve(true);for(let n=0;n<8;n++)await Promise.resolve();
 f.dispatchBackboneWorkerRequest({kind:"commitReplacement",...f.base},null);
 expect(f.service.calls).toBe(1);expect(f.posts.at(-1).status).toBe("stale");expect(f.owners.get("hub:s:d")).toBe(predecessor);expect(f.state.closed).toBe(false);
 f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base},null);
});

test("real GIS reservation is held until exact late abort and admits operations again",async()=>{
 const f=fixture(true),predecessor=f.owners.get("hub:s:d"),op={owner:"gis",serviceId:"s.gis.gismap.inference",action:"propose",operationEpoch:1,payload:{}};
 f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);expect(()=>f.registry.dispatch(op)).toThrow();expect(f.channels[0].closed).toBe(false);
 f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base},null);expect(f.posts.at(-1).status).toBe("aborted");expect(f.channels[0].closed).toBe(true);expect(f.owners.get("hub:s:d")).toBe(predecessor);expect(f.state.closed).toBe(false);expect(f.registry.dispatch(op)).toBe(true);expect(f.gisCalls).toEqual(["submitInferenceJob"]);
 f.wait.resolve(true);for(let n=0;n<8;n++)await Promise.resolve();expect(f.posts.map(x=>x.status)).toEqual(["aborted"]);
});
test("failed real GIS reservation disposes only the candidate and preserves predecessor",()=>{
 const f=fixture(true),predecessor=f.owners.get("hub:s:d");f.gisState.inferenceApprovalUndoOwner={};
 f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);expect(f.posts.at(-1).status).toBe("rejected");expect(f.channels[0].closed).toBe(true);expect(f.owners.get("hub:s:d")).toBe(predecessor);expect(f.state.closed).toBe(false);expect(f.close.admit(f.state,()=>{})).toBe(true);
 f.gisState.inferenceApprovalUndoOwner=null;expect(f.registry.dispatch({owner:"gis",serviceId:"s.gis.gismap.inference",action:"propose",operationEpoch:1,payload:{}})).toBe(true);
});

test("real Worker private listener activation failure preserves router, old artifact and GIS publication lane",()=>{
 const f=fixture(true,"typescript",undefined,true),oldOwner=f.owners.get("hub:s:d"),oldArtifact=f.state,op={owner:"gis",serviceId:"s.gis.gismap.inference",action:"propose",operationEpoch:1,payload:{}};
 f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);expect(f.posts).toEqual([{kind:"replacementReceipt",...f.base,status:"rejected"}]);expect(f.channels.length).toBe(1);expect(f.channels[0].closed).toBe(true);expect(f.owners.get("hub:s:d")).toBe(oldOwner);expect(f.state).toBe(oldArtifact);expect(f.state.closed).toBe(false);expect(f.close.admit(f.state,()=>{})).toBe(true);expect(f.registry.dispatch(op)).toBe(true);expect(f.gisCalls).toEqual(["submitInferenceJob"]);expect(f.posts.some(x=>"publication" in x)).toBe(false);
});
test("private real peer listener never emits while predecessor remains installed",async()=>{
 const f=fixture(true);f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);await f.channels[0].handler({data:[{}]});expect(f.posts).toEqual([]);expect(f.owners.get("hub:s:d")?.clientInstanceId).toBe(f.base.previousClientId);f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base},null);expect(f.channels[0].closed).toBe(true);
});

test("exact abort detaches the private listener and any captured callback stays silent",async()=>{
 const f=fixture(true),owner=f.owners.get("hub:s:d"),op={owner:"gis",serviceId:"s.gis.gismap.inference",action:"propose",operationEpoch:1,payload:{}};
 f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);const callback=f.channels[0].handler;expect(typeof callback).toBe("function");
 f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base},null);expect(f.posts.map(x=>x.status)).toEqual(["aborted"]);expect(f.channels[0].handler).toBeNull();expect(f.channels[0].closed).toBe(true);
 await callback({data:{kind:"documentBackbone",message:new Uint8Array([1])}});await callback({data:{kind:"documentBackbone",message:new Uint8Array([2])}});expect(f.peerCalls).toEqual([]);expect(f.posts.map(x=>x.status)).toEqual(["aborted"]);expect(f.owners.get("hub:s:d")).toBe(owner);expect(f.registry.dispatch(op)).toBe(true);expect(f.gisCalls).toEqual(["submitInferenceJob"]);
 f.wait.resolve(true);for(let n=0;n<8;n++)await Promise.resolve();expect(f.posts.map(x=>x.status)).toEqual(["aborted"]);
});

test("failed detach reports rejection but still closes the channel and releases GIS reservation",async()=>{
 const f=fixture(true,"typescript",undefined,false,true),old=f.owners.get("hub:s:d"),op={owner:"gis",serviceId:"s.gis.gismap.inference",action:"propose",operationEpoch:1,payload:{}};
 f.dispatchBackboneWorkerRequest({kind:"prepareReplacement",...f.base,candidate:f.candidate},null);const callback=f.channels[0].handler;f.dispatchBackboneWorkerRequest({kind:"abortReplacement",...f.base},null);
 expect(f.posts.map(x=>x.status)).toEqual(["rejected"]);expect(f.channels[0].closed).toBe(true);expect(f.owners.get("hub:s:d")).toBe(old);expect(f.registry.dispatch(op)).toBe(true);await callback({data:[{document_id:"d"}]});expect(f.posts.map(x=>x.status)).toEqual(["rejected"]);
});
