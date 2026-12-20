import {spawn} from "node:child_process";
import {createInterface} from "node:readline";
import {pipeline} from "node:stream/promises";
import { refuseProcessV1 } from "../../📖️texts/🟦️.ts";

type BoundedLineOptionsV1=Readonly<{maximumLineBytes:number;maximumLines:number;environment?:Readonly<Record<string,string|undefined>>}>;

/** 🔠️ Reads complete UTF-8 records under explicit raw byte and line bounds. */
export async function* boundedLinesV1(output:AsyncIterable<Buffer>,limits:BoundedLineOptionsV1):AsyncGenerator<string>{
 for await(const frame of lineFramesV1(output,limits.maximumLineBytes,limits.maximumLines))yield frame.line;
}

/** ✂️ Streams diagnostic output with a bounded prefix per line, draining excess bytes before resuming at the next line. */
export function clippedProcessLinesV1(output:AsyncIterable<Buffer>,maximumLineBytes:number):AsyncGenerator<Readonly<{line:string;clipped:boolean}>>{
 return lineFramesV1(output,maximumLineBytes,undefined);
}

async function* lineFramesV1(output:AsyncIterable<Buffer>,maximumLineBytes:number,maximumLines:number|undefined):AsyncGenerator<Readonly<{line:string;clipped:boolean}>>{
 const strict=maximumLines!==undefined,decoder=new TextDecoder("utf-8",{fatal:strict});
 const decode=(bytes:Buffer,clipped:boolean)=>{
  const line=decoder.decode(bytes,{stream:clipped});
  if(clipped)decoder.decode();
  return line;
 };
 let scratch=Buffer.alloc(0),used=0,lines=0,clipped=false;
 for await(const part of output){
  let start=0;
  while(start<part.length){
   const newline=part.indexOf(10,start),end=newline===-1?part.length:newline;
   const take=Math.min(end-start,maximumLineBytes-used),length=used+take;
   if(take<end-start){
    if(strict)throw refuseProcessV1("invalid","capture.child-output-line-exceeds-its-bound");
    clipped=true;
   }
   const next=part.subarray(start,start+take);
   let bytes=next;
   if(used>0||newline===-1){
    if(length>scratch.length){
     const capacity=Math.min(maximumLineBytes,Math.max(length,scratch.length*2,64));
     const grown=Buffer.allocUnsafe(capacity);
     scratch.copy(grown,0,0,used);
     scratch=grown;
    }
    next.copy(scratch,used);
    used=length;
    bytes=scratch.subarray(0,used);
   }
   if(newline===-1)break;
   if(strict&&++lines>maximumLines)throw refuseProcessV1("invalid","capture.child-output-exceeds-its-line-count");
   const clean=!strict&&!clipped&&bytes.at(-1)===13?bytes.subarray(0,-1):bytes;
   yield {line:decode(clean,clipped),clipped};
   used=0;
   clipped=false;
   start=newline+1;
  }
 }
 if(used>0||clipped){
  if(strict)throw refuseProcessV1("failed","capture.incomplete-child-output-line");
  yield {line:decode(scratch.subarray(0,used),clipped),clipped};
 }
}

/** 📄️ Streams the stdout records of an owned executable under its caller's cancellation signal. */
export async function observeProcessLinesV1(command:string,args:readonly string[],signal:AbortSignal|undefined,observe:(line:string)=>void,input?:string|AsyncIterable<Uint8Array>,limits?:BoundedLineOptionsV1):Promise<number|null>{
 if(signal?.aborted)return null;
 const child=spawn(command,args,{stdio:[input===undefined?"ignore":"pipe","pipe","ignore"],windowsHide:true,env:limits?.environment});
 const stdout=child.stdout!;
 const reader=limits===undefined?createInterface({input:stdout,crlfDelay:Infinity}):undefined;
 const lines=reader??boundedLinesV1(stdout,limits!);
 const settled=new Promise<number|null>(resolve=>{
  child.once("exit",resolve);
  child.once("error",()=>{reader?.close();stdout.destroy();resolve(null);});
 });
 if(input!==undefined){
  child.stdin?.on("error",()=>{});
  if(typeof input==="string")child.stdin?.end(input);
  else void pipeline(input,child.stdin!,{signal}).catch(()=>child.stdin?.destroy());
 }
 const abort=()=>{child.kill("SIGKILL");};
 signal?.addEventListener("abort",abort,{once:true});
 if(signal?.aborted)abort();
 try{
  for await(const line of lines){
   if(signal?.aborted)break;
   observe(line);
  }
  const code=await settled;
  return signal?.aborted?null:code;
 }finally{
  reader?.close();
  signal?.removeEventListener("abort",abort);
  if(child.exitCode===null&&child.signalCode===null)abort();
  await settled;
 }
}
