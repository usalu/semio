import {spawn} from "node:child_process";
import {settleOwnedChildV1} from "../../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🏁️settlement/🟦️.ts";
import {terminateOwnedChildTree} from "../../../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import {REMOTE_OPERATION_POLICY_V1} from "../../📐️policy/🟦️.ts";

type Capture=Readonly<{exitCode:number;stdout:string;stderr:string;truncated?:boolean}>;
export type RemoteLocalRunV1=(argv:readonly string[],input:Readonly<{root:string;environment:NodeJS.ProcessEnv;signal:AbortSignal}>)=>Promise<Capture>;

const maximumCharacters=REMOTE_OPERATION_POLICY_V1.limits.maximumTailCharacters;

/** ✂️ Keeps the authored display tail without splitting an astral character. */
export function localOutputTailV1(text:string):string{
 const start=Math.max(0,text.length-maximumCharacters),first=text.charCodeAt(start),before=text.charCodeAt(start-1);
 const split=before>=0xd800&&before<=0xdbff&&first>=0xdc00&&first<=0xdfff;
 return text.slice(split?start+1:start);
}

function captureTail(){
 const retained=Buffer.alloc(maximumCharacters*4);
 let offset=0,length=0,clipped=false;
 return {
  append(chunk:Buffer):void{
   const bytes=Math.min(chunk.length,retained.length);
   clipped||=length+chunk.length>retained.length;
   const first=Math.min(bytes,retained.length-offset),begin=chunk.length-bytes;
   chunk.copy(retained,offset,begin,begin+first);
   if(first<bytes)chunk.copy(retained,0,begin+first);
   offset=(offset+bytes)%retained.length;
   length=Math.min(retained.length,length+bytes);
  },
  read():Readonly<{text:string;truncated:boolean}>{
   const bytes=length===retained.length&&offset!==0
    ?Buffer.concat([retained.subarray(offset),retained.subarray(0,offset)])
    :retained.subarray(0,length);
   let start=0;
   if(clipped)while(start<3&&start<bytes.length&&(bytes[start]!&0xc0)===0x80)start++;
   const decoded=bytes.toString("utf8",start);
   return {text:localOutputTailV1(decoded),truncated:clipped||decoded.length>maximumCharacters};
  },
 };
}

/** 🏠️ Settles the local fallback child and retains only its bounded UTF-8 output tails. */
export const runLocalV1:RemoteLocalRunV1=async(argv,input)=>{
 if(input.signal.aborted)return{exitCode:130,stdout:"",stderr:""};
 const command=input.environment.SEMIO_REPO_BINARY||"repo";
 const child=spawn(command,[...argv],{cwd:input.root,env:input.environment,stdio:["ignore","pipe","pipe"],detached:process.platform!=="win32",windowsHide:true});
 const stdout=captureTail(),stderr=captureTail();
 let error:string|undefined;
 child.stdout.on("data",stdout.append);
 child.stderr.on("data",stderr.append);
 child.once("error",failure=>{error=failure.message;});
 const settled=settleOwnedChildV1(child,command);
 const abort=()=>terminateOwnedChildTree(child);
 input.signal.addEventListener("abort",abort,{once:true});
 if(input.signal.aborted)abort();
 try{
  const terminal=await settled;
  if(error!==undefined)stderr.append(Buffer.from(localOutputTailV1(error)));
  const out=stdout.read(),err=stderr.read();
  return{exitCode:input.signal.aborted?130:terminal.code??1,stdout:out.text,stderr:err.text,truncated:out.truncated||err.truncated};
 }finally{input.signal.removeEventListener("abort",abort);}
};
