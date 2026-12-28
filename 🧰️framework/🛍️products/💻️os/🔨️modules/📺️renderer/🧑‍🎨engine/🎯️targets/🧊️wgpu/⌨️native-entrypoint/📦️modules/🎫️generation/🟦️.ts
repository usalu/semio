import {createServer,type IncomingMessage,type ServerResponse} from "node:http";
import {randomBytes,timingSafeEqual} from "node:crypto";
import {basename,isAbsolute,resolve} from "node:path";
import {once} from "node:events";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {createRequestedIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {nativeRuntimeModelHeadsV1,withNativeRuntimeReplacementModelsV1,type NativeModuleSource,type NativeRuntimeModelsV1} from "../🟦️.ts";
import offerSchema from "../🧬️schema/📜️generation-offer.json" with {type:"json"};
import {encodeNativeGenerationChannelV1} from "../📋️contract/🔐️generation-channel.ts";

type Offer=Readonly<{schema:"semio.native.generation-offer/v1";offerId:string;profile:"prototype"|"release";modules:readonly Readonly<{pluginId:string;packageId:string;wasmSha256:string;semanticDescriptorSha256:string;root:string;consumes:readonly string[]}>[]}>;
type Slot={offer:Offer;signature:string;inputs:string;release:()=>void;completion:Promise<void>;recheck:()=>Promise<void>};
const MAX_ACCEPTED=offerSchema.$defs.Policy.const.maximumAccepted,MAX_RELEASED=offerSchema.$defs.Policy.const.maximumReleased,MAX_RESPONSE=offerSchema.$defs.Policy.const.maximumResponseBytes;

function offerFor(scope:NativeRuntimeModelsV1,offerId:string):Offer {
 const modules=scope.models.map(({intent,consumes,model})=>Object.freeze({pluginId:intent.pluginId,packageId:model.receipt.packageId,wasmSha256:model.receipt.wasmSha256,semanticDescriptorSha256:model.receipt.semanticDescriptorSha256,root:model.root,consumes}));
 const offer={schema:"semio.native.generation-offer/v1" as const,offerId,profile:scope.mode,modules};
 if(validateJsonSchemaSubset(offerSchema,offer).length||new Set(modules.map(row=>row.pluginId)).size!==modules.length||modules.some(row=>!isAbsolute(row.root)||resolve(row.root)!==row.root||!/^[a-f0-9]{24}$/u.test(basename(row.root))))throw Error("Closed retained Native generation offer required");
 if(Buffer.byteLength(JSON.stringify(offer),"utf8")>MAX_RESPONSE)throw Error("Native generation offer exceeds its byte limit");
 return Object.freeze({...offer,modules:Object.freeze(modules)});
}

function authorized(request:IncomingMessage,secret:Buffer):boolean {
 const text=request.headers.authorization;if(typeof text!=="string"||!text.startsWith("Bearer "))return false;
 const value=Buffer.from(text.slice(7),"utf8"),matches=value.length===secret.length&&timingSafeEqual(value,secret);value.fill(0);return matches;
}

function reply(response:ServerResponse,status:number,value?:unknown):void {
 response.statusCode=status;response.setHeader("Cache-Control","no-store");response.setHeader("Content-Type","application/json");
 if(value===undefined){response.end();return}
 const encoded=JSON.stringify(value);response.setHeader("Content-Length",Buffer.byteLength(encoded,"utf8"));response.end(encoded);
}

/** 🔐️ Holds every offered model group until its child rejects, retires, or exits. */
export async function withNativeGenerationBrokerV1<T>(workspace:string,invocation:ScriptInvocation,readModules:(control:ResourceLeaseControl)=>Promise<readonly NativeModuleSource[]>,control:ResourceLeaseControl,abiDigest:string,body:(bootstrap:string,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 const stop=new AbortController(),phase=createRequestedIssuedResourceControlV1(control,0,stop.signal);
 const secret=Buffer.from(randomBytes(32).toString("hex"),"utf8"),accepted=new Map<string,Slot>(),released=new Set<string>(),settling=new Map<string,Promise<void>>(),tasks=new Set<Promise<unknown>>();
 const remember=(id:string)=>{released.add(id);if(released.size>MAX_RELEASED)released.delete(released.values().next().value!)};
 let active=true,requests=0,pending:Slot|undefined,opening:Promise<Slot|undefined>|undefined,accepting:{id:string;result:Promise<number>}|undefined,advertising:{slot:Slot;result:Promise<void>}|undefined,lastSignature:string|undefined,lastRoots:string|undefined,lastInputs:string|undefined,lastAcceptedId:string|undefined,retryAt:number|undefined,rejectedKey:string|undefined,rejectedCount=0;
 const nextOfferId=()=>{for(let attempt=0;attempt<8;attempt++){const id=randomBytes(16).toString("hex");if(!accepted.has(id)&&!released.has(id)&&!settling.has(id)&&pending?.offer.offerId!==id)return id}throw Error("Unique Native generation offer required")};
 const snapshot=async()=>Object.freeze((await readModules(phase)).map(row=>Object.freeze({pluginId:row.pluginId,cratePath:row.cratePath,consumes:Object.freeze([...row.consumes])})));
 const current=async(slot:Slot)=>{const before=await snapshot();if(JSON.stringify(before)!==slot.inputs)return false;const roots=await nativeRuntimeModelHeadsV1(workspace,invocation,before,phase);const after=await snapshot();return JSON.stringify(after)===slot.inputs&&JSON.stringify(roots)===JSON.stringify(slot.offer.modules.map(row=>row.root));};
 const open=():Promise<Slot|undefined>=>{
  if(opening)return opening;
  if(!active||accepted.size+settling.size>=MAX_ACCEPTED)return Promise.resolve(undefined);
  let ready!:(value:Slot|undefined)=>void,refuse!:(error:unknown)=>void;
  const result=new Promise<Slot|undefined>((yes,no)=>{ready=yes;refuse=no});
  const task=(async()=>{
   const modules=await snapshot(),inputs=JSON.stringify(modules);
   if(inputs===lastInputs&&lastRoots!==undefined&&(retryAt===undefined||performance.now()<retryAt)&&JSON.stringify(await nativeRuntimeModelHeadsV1(workspace,invocation,modules,phase))===lastRoots){ready(undefined);return}
   return withNativeRuntimeReplacementModelsV1(workspace,invocation,modules,phase,abiDigest,async scope=>{
   await Promise.resolve();
   const offer=offerFor(scope,nextOfferId()),signature=JSON.stringify(offer.modules);
   if(!active||signature===lastSignature&&inputs===lastInputs&&(retryAt===undefined||performance.now()<retryAt)){ready(undefined);return}
   if(inputs!==lastInputs||JSON.stringify(offer.modules.map(row=>row.root))!==lastRoots){rejectedKey=undefined;rejectedCount=0;retryAt=undefined}
   let release!:()=>void;const retained=new Promise<void>(yes=>{release=yes});
   const slot:Slot={offer,signature,inputs,release,completion:Promise.resolve(),recheck:scope.recheck};
   slot.completion=task;
   pending=slot;ready(slot);await retained;
  });})();
  tasks.add(task);void task.then(()=>tasks.delete(task),error=>{tasks.delete(task);refuse(error)});
  opening=result.finally(()=>{opening=undefined});return opening;
 };
 const deferRejected=(slot:Slot)=>{
  const key=JSON.stringify([slot.inputs,slot.signature]);rejectedCount=key===rejectedKey?Math.min(rejectedCount+1,6):0;rejectedKey=key;
  retryAt=performance.now()+Math.min(offerSchema.$defs.Policy.const.rejectedRetryMilliseconds*2**rejectedCount,offerSchema.$defs.Policy.const.rejectedRetryMaximumMilliseconds);
  lastSignature=slot.signature;lastInputs=slot.inputs;lastRoots=JSON.stringify(slot.offer.modules.map(row=>row.root));lastAcceptedId=undefined;
 };
 const invalidatePending=async(slot:Slot):Promise<void>=>{
  if(pending!==slot)return;
  pending=undefined;if(advertising?.slot===slot)advertising=undefined;deferRejected(slot);slot.release();const id=slot.offer.offerId;
  const done=slot.completion.then(()=>remember(id),error=>{remember(id);console.warn("Native invalidated model cleanup failed:",error instanceof Error?error.message:String(error))});settling.set(id,done);try{await done}finally{settling.delete(id)}
 };
 const confirm=async(slot:Slot,id:string):Promise<number>=>{
  if(accepted.size+settling.size>=MAX_ACCEPTED)return 429;
  let isCurrent:boolean;try{await slot.recheck();isCurrent=await current(slot)}catch{await invalidatePending(slot);return 409}
  if(!active||pending!==slot)return accepted.has(id)?204:409;
  if(!isCurrent){pending=undefined;if(advertising?.slot===slot)advertising=undefined;slot.release();const done=slot.completion.then(()=>remember(id));settling.set(id,done);try{await done}finally{settling.delete(id)}return 409}
  if(accepted.size+settling.size>=MAX_ACCEPTED)return 429;
  accepted.set(id,slot);retryAt=undefined;rejectedKey=undefined;rejectedCount=0;lastSignature=slot.signature;lastInputs=slot.inputs;lastRoots=JSON.stringify(slot.offer.modules.map(row=>row.root));lastAcceptedId=id;pending=undefined;if(advertising?.slot===slot)advertising=undefined;return 204;
 };
 const server=createServer((request,response)=>{
  if(requests>=16){reply(response,503);return}requests++;
  const operation=(async()=>{
   if(!active||!authorized(request,secret)){reply(response,403);return}
   if(request.headers["transfer-encoding"]!==undefined||request.headers["content-length"]!==undefined&&request.headers["content-length"]!=="0"){reply(response,400);return}
   if(request.method==="GET"&&request.url==="/v1/ping"){reply(response,204);return}
   if(request.method==="GET"&&request.url==="/v1/offer"){
    if(!pending&&accepted.size+settling.size>=MAX_ACCEPTED){
     const modules=await snapshot(),inputs=JSON.stringify(modules),roots=inputs===lastInputs?JSON.stringify(await nativeRuntimeModelHeadsV1(workspace,invocation,modules,phase)):undefined;
     if(!active){reply(response,503);return}
     if(accepted.size+settling.size>=MAX_ACCEPTED){const changed=inputs!==lastInputs||roots!==lastRoots||retryAt!==undefined&&performance.now()>=retryAt;reply(response,changed?429:204,changed?{schema:"semio.native.generation-wait/v1",reason:"retained-generations"}:undefined);return}
    }
    const slot=pending??await open();if(!active){reply(response,503);return}
    if(!slot){reply(response,204);return}
    if(!advertising||advertising.slot!==slot){const result=slot.recheck();advertising={slot,result};void result.catch(()=>{})}
    try{await advertising.result;if(!await current(slot)){await invalidatePending(slot);reply(response,409);return}}catch{await invalidatePending(slot);reply(response,409);return}if(!active||pending!==slot){reply(response,409);return}reply(response,200,slot.offer);return;
   }
   const match=request.method==="POST"?/^\/v1\/(accept|reject|retire)\/([a-f0-9]{32})$/u.exec(request.url??""):null;
   if(!match){reply(response,404);return}
   const [,action,id]=match;
   if(action==="accept"&&accepted.has(id!)){reply(response,204);return}
   if((action==="retire"||action==="reject")&&released.has(id!)){reply(response,204);return}
   if((action==="retire"||action==="reject")&&settling.has(id!)){await settling.get(id!);reply(response,204);return}
   if(action==="retire"){const slot=accepted.get(id!);if(!slot){reply(response,404);return}accepted.delete(id!);if(id===lastAcceptedId){lastSignature=undefined;lastRoots=undefined;lastInputs=undefined;lastAcceptedId=undefined;retryAt=undefined}slot.release();const done=slot.completion.then(()=>remember(id!));settling.set(id!,done);try{await done}finally{settling.delete(id!)}reply(response,204);return}
   const slot=pending;if(!slot||slot.offer.offerId!==id){reply(response,409);return}
   if(action==="accept"){if(accepting&&accepting.id!==id){reply(response,503);return}if(!accepting){const result=confirm(slot,id!);accepting={id:id!,result};void result.finally(()=>{if(accepting?.result===result)accepting=undefined}).catch(()=>{})}reply(response,await accepting.result);return}
   pending=undefined;if(advertising?.slot===slot)advertising=undefined;deferRejected(slot);slot.release();const done=slot.completion.then(()=>remember(id!));settling.set(id!,done);try{await done}finally{settling.delete(id!)}reply(response,204);
  })().catch(()=>{if(!response.headersSent)reply(response,500);else response.destroy()});
  tasks.add(operation);void operation.finally(()=>{tasks.delete(operation);requests--});
 });
 server.maxConnections=16;server.requestTimeout=5000;server.headersTimeout=5000;server.maxRequestsPerSocket=32;
 let result:T|undefined,primary:unknown,failed=false;
 try{
  server.listen(0,"127.0.0.1");await once(server,"listening");
  const address=server.address();if(!address||typeof address==="string")throw Error("Native generation broker requires loopback");
  const bootstrap=encodeNativeGenerationChannelV1(address.port,secret.toString("utf8"));
  result=await body(bootstrap,control);
 }catch(error){failed=true;primary=error}
 finally{
  active=false;stop.abort();pending?.release();for(const slot of accepted.values())slot.release();accepted.clear();
  if(server.listening){server.closeAllConnections();await new Promise<void>(done=>server.close(()=>done()))}
  await Promise.allSettled([...tasks]);secret.fill(0);
 }
 if(failed)throw primary;checkResourceLeaseControl(control);return result as T;
}
