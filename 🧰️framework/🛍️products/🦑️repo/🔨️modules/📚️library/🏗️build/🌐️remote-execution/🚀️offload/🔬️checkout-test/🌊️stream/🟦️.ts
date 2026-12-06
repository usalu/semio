import schema from "./🧬️session.json" with {type:"json"};
import {observeProcessLinesV1} from "../../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1} from "../📐️policy/🟦️.ts";
import {profileMarkV1} from "../../../../⏱️profile/🟨️.mjs";

const policy=CHECKOUT_TEST_POLICY_V1.stream,maximumChunkText=policy.maximumChunkBytes*2,maximumLineBytes=maximumChunkText*6+64;
export type CheckoutDecoderCheckpointV1=Readonly<{pending:readonly number[];started:boolean}>;
type Accepted=Readonly<{accepted:true;index:number;offset:number;ended:boolean;text:string;origin:string;checkpoint:CheckoutDecoderCheckpointV1}>;
type Decision=Accepted|Readonly<{accepted:false;ended:true}>;

type ResponseDefinition="ready"|"accepted"|"refused";
const responses:Partial<Record<ResponseDefinition,CompiledJsonSchemaSubset>>={};
function rowOf(line:string|undefined,definition:ResponseDefinition):unknown{
 if(line===undefined)return undefined;
 try{
  const row:unknown=JSON.parse(line);
  const contract=responses[definition]??=compileJsonSchemaSubset(schema.definitions[definition]);
  return contract.validate(row).length?undefined:row;
 }catch{return undefined;}
}

/** 📡️ Exchanges closed live-output records with the same launcher-bound binary used by the selector. */
export function openNativeCheckoutOutputV1(executable:string,nonce:string,parent:AbortSignal){
 const stop=new AbortController(),signal=AbortSignal.any([parent,stop.signal]);
 let started=false,offset=0;
 let queued:Buffer|undefined,receive:((line:string|undefined)=>void)|undefined,wake:(()=>void)|undefined,finished=false;
 const finish=():void=>{
  finished=true;
  const waiting=receive;
  receive=undefined;
  waiting?.(undefined);
  wake?.();
 };
 async function* frames():AsyncGenerator<Uint8Array>{
  while(!finished&&!signal.aborted){
   if(queued===undefined)await new Promise<void>(resolve=>{wake=resolve;});
   wake=undefined;
   if(finished||signal.aborted)return;
   const frame=queued;
   queued=undefined;
   if(frame!==undefined)yield frame;
  }
 }
 const abort=():void=>{finish();stop.abort();};
 signal.addEventListener("abort",finish,{once:true});
 if(signal.aborted)finish();
 const environment=process.platform==="win32"?{SystemRoot:process.env.SystemRoot}:{};
 const child=observeProcessLinesV1(executable,[schema.argument],signal,line=>{
  const waiting=receive;
  receive=undefined;
  if(waiting===undefined){abort();return;}
  waiting(line);
 },frames(),{maximumLineBytes,maximumLines:policy.maximumChunks+1,environment}).catch(()=>null).finally(()=>{
  signal.removeEventListener("abort",finish);
  finish();
 });
 const exchange=async(request:{nonce:string}|{chunk:string}):Promise<string|undefined>=>{
  if(finished||signal.aborted||receive!==undefined||queued!==undefined)return undefined;
  const encoded=Buffer.from(JSON.stringify(request)+"\n","utf8");
  if(encoded.byteLength>maximumLineBytes)return undefined;
  const deadline=setTimeout(abort,policy.drainMilliseconds);
  try{return await new Promise<string|undefined>(resolve=>{
   receive=resolve;
   queued=encoded;
   wake?.();
  });}
  finally{clearTimeout(deadline);}
 };
 const ready=exchange({nonce}).then(line=>{
  if(rowOf(line,"ready")===undefined)return false;
  profileMarkV1("tool.fleet.output.stream.native");
  return true;
 });
 return Object.freeze({
  async accept(raw:Uint8Array,phase:AbortSignal=parent):Promise<Decision|undefined>{
   if(phase.aborted)return undefined;
   if(phase!==parent)phase.addEventListener("abort",abort,{once:true});
   try{
    if(!await ready||signal.aborted||phase.aborted)return undefined;
    if(raw.byteLength>maximumChunkText)return {accepted:false,ended:true};
    const chunk=new TextDecoder().decode(raw),line=await exchange({chunk});
    const answer=(rowOf(line,"accepted")??rowOf(line,"refused")) as Decision|undefined;
    if(answer?.accepted){
     let data:unknown;try{data=JSON.parse(chunk)?.data;}catch{return undefined;}
     if(typeof data!=="string"||!/^[A-Za-z0-9+/]*={0,2}$/u.test(data))return undefined;
     let length=data.length;while(length>0&&data[length-1]==="=")length--;
     if(answer.offset!==offset+Math.floor(length*3/4))return undefined;
    }
    if(answer?.accepted&&!answer.checkpoint.started&&(started||answer.text!==""||answer.offset!==answer.checkpoint.pending.length))return undefined;
    if(answer?.accepted&&answer.checkpoint.pending.length){
     const pending=answer.checkpoint.pending;
     if(pending.length>3||pending.length>answer.offset)return undefined;
     try{if(new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(Uint8Array.from(pending),{stream:true})!=="")return undefined;}
     catch{return undefined;}
    }
    if(answer?.accepted){started=answer.checkpoint.started;offset=answer.offset;}
    return answer;
   }finally{if(phase!==parent)phase.removeEventListener("abort",abort);}
  },
  async close():Promise<void>{
   if(!finished)finish();
   const deadline=setTimeout(abort,policy.drainMilliseconds);
   try{await child;}finally{clearTimeout(deadline);}
  },
 });
}
