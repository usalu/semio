import {mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {beginWatchedOperationV1,watchDirectoryV1,type WatchHandleV1} from "../../../../🩺️watchdog/🗄️store/🟦️.ts";
import {checkoutTestOverlayInputV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import type {CheckoutTestBeginV1,CheckoutTestOverlayPortV1} from "../../🔬️checkout-test/👷️worker/🟦️.ts";
import {awaitCheckoutRevisionV1,type CheckoutTestReplicaV1} from "../../🔬️checkout-test/🧭️replica/🟦️.ts";
import {createRemoteProgressV1,REMOTE_OPERATION_POLICY_V1 as policy,remoteBudgetV1,remoteFaultLineV1,remoteFaultV1,remoteOperationProblemV1,remoteOperationTableV1,resolveRemoteOperationV1,type RemoteAdoptionV1,type RemoteFaultV1,type RemoteOperationRequestV1,type RemoteOperationResultV1,type RemoteOperationRowV1} from "../📐️policy/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;
type Streams=Readonly<{exitCode:number;stdout:Uint8Array;stderr:Uint8Array}>;

/** 🖐️ How a worker ends the processes of an operation: the group of a recorded pid, first politely, then for good after the grace. Tests replace it. */
export type RemoteStopPortV1=(pid:number,graceMilliseconds:number)=>Promise<void>;

/** 🛑️ The processes of this machine: SIGTERM to the group of the recorded pid, SIGKILL after the grace when it still lives. */
export const REMOTE_STOP_V1:RemoteStopPortV1=async(pid,graceMilliseconds)=>{
 const send=(signal:NodeJS.Signals):boolean=>{try{process.kill(-pid,signal);return true;}catch{try{process.kill(pid,signal);return true;}catch{return false;}}};
 if(!send("SIGTERM"))return;
 await new Promise<void>(done=>{setTimeout(done,graceMilliseconds).unref?.();});
 send("SIGKILL");
};

/** 👷️ The remote operation capability of a worker: the capabilities it offers (platform properties) and the decision about one request. */
export type RemoteOperationsV1=Readonly<{capabilities:readonly string[];begin(request:RemoteOperationRequestV1,signal:AbortSignal,inputs?:(path:string)=>Promise<Uint8Array>):Promise<CheckoutTestBeginV1>}>;

/** 🏗️ Builds the capability from its seams: the replica view, the `repo` binary, the checkout and its environment, the operation table (default: the catalogue of this code), free memory (`available`, MB), the overlay port of the checkout test, the publisher of a sealed generation (`publish`, the head it uploaded), the stop port and the clock. A request runs only on a Ready machine whose replica holds the requester's cut and every base of the changeset, with the capability, the memory headroom and the allowed operation; every refusal is typed and bilingual, a machine that merely cannot take it right now refuses (the scheduler tries the next one), an operation that is not allowed fails for good. The command line is built from the catalogue (`resolveRemoteOperationV1`), never from a string of the request. */
export function createRemoteOperationsV1(input:Readonly<{root:string;replica:CheckoutTestReplicaV1;repo:string;environment:Environment;capabilities:readonly string[];available:()=>Promise<number>;table?:ReadonlyMap<string,RemoteOperationRowV1>;overlay?:CheckoutTestOverlayPortV1;publish?:()=>Promise<RemoteAdoptionV1|undefined>;stop?:RemoteStopPortV1;watch?:(options:Parameters<typeof beginWatchedOperationV1>[0])=>WatchHandleV1;directory?:string;waitMilliseconds?:number;pollMilliseconds?:number;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>):RemoteOperationsV1{
 const table=input.table??remoteOperationTableV1(),now=input.now??Date.now,stop=input.stop??REMOTE_STOP_V1,watch=input.watch??beginWatchedOperationV1,registry=input.directory??resolve(input.root,".cache",...policy.registry.directory.split("/"));
 const fail=(fault:RemoteFaultV1):CheckoutTestBeginV1=>({kind:"fail",code:3,message:remoteFaultLineV1(fault)}),refuse=(fault:RemoteFaultV1,reason:"not-ready"|"replica-behind"|"input-differs"="not-ready"):CheckoutTestBeginV1=>({kind:"refuse",reason,message:remoteFaultLineV1(fault)});
 return Object.freeze({
  capabilities:input.capabilities,
  async begin(request,signal,inputs){
   const problem=remoteOperationProblemV1("Request",request);
   if(problem!==undefined)return fail(remoteFaultV1("refused-argument",{operation:"?",detail:problem.slice(0,120)}));
   const id=request.operation.id,resolved=resolveRemoteOperationV1(table,id,request.operation.arguments);
   if(!resolved.ok)return fail(resolved.fault);
   const spec=resolved.row.spec,target=request.target;
   if(target.kind==="worker"&&target.name!==input.replica.origin)return refuse(remoteFaultV1("not-ready",{detail:target.name}));
   const capability=target.kind==="any"?target.capability:spec.capability;
   if(!input.capabilities.includes(spec.capability)||capability!==spec.capability)return refuse(remoteFaultV1("no-capability",{capability:spec.capability}));
   const ready=await input.replica.ready();
   if(!ready.ready)return refuse(remoteFaultV1("not-ready",{detail:ready.detail}));
   const overlay=request.overlay;
   if(overlay!==undefined&&(input.overlay===undefined||inputs===undefined||!overlay.every(row=>(row.op==="write")===(row.after!==undefined))))return fail(remoteFaultV1("refused-overlay",{detail:"overlay"}));
   const first=overlay?.[0]?.path??".",held=await awaitCheckoutRevisionV1({replica:input.replica,need:request.cut,file:first,fileSha256:"",...overlay===undefined?{bases:[]}:{bases:overlay.map(row=>({file:row.path,sha256:row.base}))},signal,...input.waitMilliseconds===undefined?{}:{waitMilliseconds:input.waitMilliseconds},...input.pollMilliseconds===undefined?{}:{pollMilliseconds:input.pollMilliseconds},...input.now?{now:input.now}:{},...input.sleep?{sleep:input.sleep}:{}});
   if(!held.held)return held.reason==="file"?refuse(remoteFaultV1("base",{detail:held.detail}),"input-differs"):refuse(remoteFaultV1("behind",{detail:held.detail}),"replica-behind");
   const budget=remoteBudgetV1(resolved.row,request.budget),available=await input.available(),needed=budget.memoryMegabytes+policy.headroom.reserveMegabytes;
   if(available<needed)return refuse(remoteFaultV1("no-headroom",{available:Math.floor(available),needed}));
   const cut=(await input.replica.cut())??request.cut;
   let built:Awaited<ReturnType<CheckoutTestOverlayPortV1>>|undefined;
   if(overlay!==undefined)try{built=await input.overlay!({nonce:request.nonce,entries:overlay,read:after=>inputs!(checkoutTestOverlayInputV1(after))});}catch(error){return refuse(remoteFaultV1("refused-overlay",{detail:String((error as Error)?.message??error).slice(0,200)}));}
   const directory=built?.directory??input.root,environment={...Object.fromEntries(Object.entries(input.environment).filter((row):row is [string,string]=>row[1]!==undefined)),SEMIO_TEST_FILE_OFFLOAD:"never",SEMIO_LANGUAGE:request.language,...built===undefined?{}:{SEMIO_WORKSPACE_ROOT:built.directory,SEMIO_MACHINE_STATE_DIRECTORY:resolve(input.root,".cache")}};
   const started=now(),progress=createRemoteProgressV1(now),spawned=join(registry,`${request.nonce}.json`);
   let handle:WatchHandleV1|undefined,pid=0,tail="";
   const finishWatch=(outcome:"ok"|"failed"|"cancelled"):void=>{try{handle?.end(outcome);}catch{}try{rmSync(spawned,{force:true});}catch{}try{built?.dispose();}catch{}};
   return{
    kind:"run",argv:[input.repo,...resolved.argv],cwd:directory,nonce:request.nonce,origin:input.replica.origin,env:environment,
    dispose():void{try{built?.dispose();}catch{}},
    onSpawn(child:number){
     pid=child;
     try{mkdirSync(registry,{recursive:true});writeFileSync(spawned,JSON.stringify({version:1,nonce:request.nonce,operation:id,pid:child,startedAtMilliseconds:started,budgetSeconds:budget.seconds}));}catch{}
     try{handle=watch({directory:input.directory===undefined?watchDirectoryV1(input.root,input.environment):join(registry,"watch"),kind:policy.registry.watchKind,agent:input.replica.origin,id:`remote-${request.nonce.slice(0,12)}`,stages:[{id:"run",budgetMilliseconds:budget.seconds*1000}],pid:child});handle.stage("run");}catch{handle=undefined;}
    },
    onOutput(chunk:Buffer){
     tail=(tail+chunk.toString("utf8")).slice(-policy.limits.maximumTailCharacters);
     const latest=progress.push(chunk.toString("utf8"));
     if(latest!==undefined)try{handle?.beat({done:latest.done,total:latest.total});}catch{}
    },
    async onEnd(how:"ended"|"cancelled"|"timeout"){
     if(how!=="ended"&&pid>0)await stop(pid,policy.cancel.graceMilliseconds).catch(()=>{});
     finishWatch(how==="ended"?"ok":"cancelled");
    },
    async finish(streams:Streams):Promise<Streams>{
     const text=new TextDecoder(),out=text.decode(streams.stdout),err=text.decode(streams.stderr),limit=policy.limits.maximumTailCharacters,seconds=Math.round((now()-started)/100)/10;
     let result:Record<string,unknown>|undefined;
     try{const value=JSON.parse(out);if(typeof value==="object"&&value!==null&&!Array.isArray(value))result=value as Record<string,unknown>;}catch{}
     let adoption:RemoteAdoptionV1|undefined,fault:RemoteFaultV1|undefined;
     if(streams.exitCode!==0)fault=remoteFaultV1("failed",{operation:id,code:streams.exitCode,tail:(err||out).slice(-300)});
     else if(spec.adopts==="graph-generation"){
      try{adoption=await input.publish?.();}catch{adoption=undefined;}
      if(adoption===undefined)fault=remoteFaultV1("adoption",{detail:"no sealed generation head was published"});
     }
     const answer:RemoteOperationResultV1={version:1,kind:"operation",origin:input.replica.origin,operation:id,status:fault===undefined?"done":"failed",exitCode:streams.exitCode,seconds,tail:{stdout:out.slice(-limit),stderr:err.slice(-limit)},...result===undefined||JSON.stringify(result).length>limit*8?{}:{result},...adoption===undefined?{}:{adoption},...fault===undefined?{}:{fault}};
     finishWatch(fault===undefined?"ok":"failed");
     const bytes=new TextEncoder().encode(JSON.stringify(answer));
     if(bytes.length>policy.limits.maximumResultBytes)return{exitCode:1,stderr:streams.stderr,stdout:new TextEncoder().encode(JSON.stringify({...answer,result:undefined,tail:{stdout:"",stderr:""},status:"failed",fault:remoteFaultV1("too-large",{maximum:policy.limits.maximumResultBytes})}))};
     return{exitCode:fault===undefined?0:1,stderr:streams.stderr,stdout:bytes};
    },
   };
  },
 });
}
