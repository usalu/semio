import {meshAnswerV1,meshCallRefusalV1,meshInputRefusalV1,meshPolicyVerbsV1,type MeshCommandLanguageV1,type MeshRunResultV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const as Readonly<Record<string,Readonly<Record<MeshCommandLanguageV1,string>>>>;
type Refusal=Readonly<{key:string;values:Readonly<Record<string,string|number>>}>;
/** 📨️ One question of the stream.
 * @see ./🧬️schema/🔣️.json the `Request` definition */
export type MeshLineRequestV1=Readonly<{id:string|number;origin:string;verb:string;input?:Readonly<Record<string,unknown>>}>;
/** 🔌️ What the stream needs: the bytes of standard input, the question to a peer, the texts, the outputs and the cancel signal. */
export type MeshLinesPortsV1=Readonly<{input:AsyncIterable<Uint8Array|string>;ask:(origin:string,verb:string,input:string|undefined)=>Promise<MeshRunResultV1>;script:string;say:(key:string,values?:Refusal["values"])=>string;write:(line:string)=>void;refuse:(text:string)=>void;signal:AbortSignal}>;

/** 🗣️ One text of the stream in one language, its `{name}` placeholders filled. */
export function meshLinesTextV1(language:MeshCommandLanguageV1,key:string,values:Refusal["values"]={}):string{
 const row=messages[key];if(row===undefined)throw Error(`mesh-text-unknown:${key}`);
 return row[language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
}

/** ✂️ The lines of a byte stream as they arrive; a character cut at a chunk border stays whole and an unfinished last line is given too. */
export async function* meshInputLinesV1(input:AsyncIterable<Uint8Array|string>):AsyncGenerator<string>{
 const decoder=new TextDecoder();let rest="";
 for await(const chunk of input){
  const parts=(rest+(typeof chunk==="string"?chunk:decoder.decode(chunk,{stream:true}))).split("\n");
  rest=parts.pop()!;yield*parts;
 }
 rest+=decoder.decode();
 if(rest!=="")yield rest;
}

/** 🔎️ The request a line holds, or why it holds none; `line` is its number in the input, from 1. */
export function meshLineRequestV1(text:string,line:number):Readonly<{request:MeshLineRequestV1}|{id:string|number|null;refusal:Refusal}>{
 const object=(value:unknown):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&!Array.isArray(value);
 let value:unknown;try{value=JSON.parse(text);}catch{}
 if(!object(value))return {id:null,refusal:{key:"lines.refuse.broken",values:{line}}};
 const {id,origin,verb,input,...more}=value,named=typeof id==="string"||Number.isInteger(id);
 if(!named||typeof origin!=="string"||typeof verb!=="string"||input!==undefined&&!object(input)||Object.keys(more).length>0)return {id:named?id as string|number:null,refusal:{key:"lines.refuse.request",values:{line}}};
 return {request:value as MeshLineRequestV1};
}

/** 🚪️ Why a request is not asked (`undefined` when it is): a verb that changes a machine, then the checks of a single call. */
export function meshLineRefusalV1(request:MeshLineRequestV1):Refusal|undefined{
 const reads=policy.readVerbs as readonly string[];
 if(!reads.includes(request.verb)&&meshPolicyVerbsV1.includes(request.verb))return {key:"lines.refuse.changes",values:{verb:request.verb,list:reads.join(", ")}};
 return meshCallRefusalV1(request.origin,request.verb,[])??meshInputRefusalV1(request.verb,request.input===undefined?undefined:JSON.stringify(request.input));
}

/** 🔁️ Answers the questions of the input one after the other, one JSON line each, written as soon as it is there. A refused or failed question is a line with its error; the end of the input ends with 0, `signal` ends with the cancel status after the running question, a stream that cannot be read or written ends with the status of `Policy.exit.broken`.
 * @see ./🧬️schema/🔣️.json the `Answer` definition */
export async function meshLinesV1(ports:MeshLinesPortsV1):Promise<number>{
 const lines=meshInputLinesV1(ports.input),stopped=new Promise<undefined>(resolve=>{if(ports.signal.aborted)resolve(undefined);else ports.signal.addEventListener("abort",()=>resolve(undefined),{once:true});});
 const reply=(id:string|number|null,refusal:Refusal,line?:number)=>({id,status:policy.exit.refused,refusal:refusal.key,...line===undefined?{}:{line},error:ports.say(refusal.key,refusal.values)});
 const answer=async(text:string,line:number)=>{
  const read=meshLineRequestV1(text,line);
  if("refusal" in read)return reply(read.id,read.refusal,line);
  const {id,origin,verb,input}=read.request,refusal=meshLineRefusalV1(read.request);
  if(refusal!==undefined)return reply(id,refusal);
  const outcome=await ports.ask(origin,verb,input===undefined?undefined:JSON.stringify(input));
  return outcome.error===undefined?{id,status:outcome.status,answer:meshAnswerV1(origin,outcome)}:reply(id,{key:"refuse.spawn",values:{script:ports.script,error:outcome.error}});
 };
 try{
  for(let line=1;;line++){
   const next=lines.next();next.catch(()=>{});
   const step=await Promise.race([next,stopped]);
   if(step===undefined||ports.signal.aborted)return policy.exit.cancelled;
   if(step.done)return 0;
   if(step.value.trim()!=="")ports.write(JSON.stringify(await answer(step.value,line)));
  }
 }catch(error){
  ports.refuse(ports.say("lines.refuse.stream",{error:error instanceof Error?error.message:String(error)}));
  return policy.exit.broken;
 }
}
