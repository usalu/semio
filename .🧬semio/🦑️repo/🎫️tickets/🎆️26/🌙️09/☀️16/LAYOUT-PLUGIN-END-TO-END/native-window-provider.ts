import{createHash,randomUUID}from"node:crypto";
import{spawn}from"node:child_process";
import{mkdir,readFile,rm,writeFile,rename,lstat}from"node:fs/promises";
import{join}from"node:path";
import type{NativeWindowObservationV1}from"./native-window-continuation.ts";

export type NativeWindowCaptureRequest=Readonly<{ordinal:number;pid:number;expectedWindowId:string;stateScopeId:string;spaceId:string;documentId:string;editWitness:string;directory:string;signal:AbortSignal}>;
export interface NativeWindowEvidenceProvider{capture(request:NativeWindowCaptureRequest):Promise<NativeWindowObservationV1>}
export class NativeWindowCaptureError extends Error{constructor(readonly code:string){super(`Native window capture: ${code}`);}}
export type NativeWindowCaptureRunner=(binary:string,args:readonly string[],signal:AbortSignal)=>Promise<string>;
const hash=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex");
const validText=(value:string,max:number)=>typeof value==="string"&&value.length>0&&value.length<=max&&!value.includes("\0");
const run:NativeWindowCaptureRunner=(binary,args,signal)=>new Promise((resolve,reject)=>{const child=spawn(binary,args,{signal,stdio:["ignore","pipe","pipe"]});let out="",err="",failure:Error|undefined;child.stdout.setEncoding("utf8");child.stderr.setEncoding("utf8");child.stdout.on("data",value=>{out+=value;if(out.length>4096)child.kill();});child.stderr.on("data",value=>{err+=value;if(err.length>4096)child.kill();});child.on("error",error=>{failure=error;});child.on("close",code=>{if(failure)return reject(failure);if(code!==0)return reject(new NativeWindowCaptureError(/^[a-z-]+$/.test(err.trim())?err.trim():"capture-failed"));if(!/^[1-9][0-9]*\n$/.test(out))return reject(new NativeWindowCaptureError("invalid-result"));resolve(out.trim());});});
/** 🪟 Captures an independently observed window without requesting operating system permissions. */
export function nativeWindowEvidenceProvider(binary:string,platform=process.platform,runner:NativeWindowCaptureRunner=run):NativeWindowEvidenceProvider{return{async capture(request){
 const{ordinal,pid,expectedWindowId,stateScopeId,spaceId,documentId,editWitness,directory,signal}=request;
 if(platform!=="darwin")throw new NativeWindowCaptureError("unsupported-host");
 if(!Number.isSafeInteger(ordinal)||ordinal<1||!Number.isSafeInteger(pid)||pid<2||!/^[1-9][0-9]{0,9}$/.test(expectedWindowId)||BigInt(expectedWindowId)>0xffff_ffffn||!validText(stateScopeId,64)||!validText(spaceId,128)||!validText(documentId,128)||!validText(editWitness,512))throw new NativeWindowCaptureError("invalid-arguments");
 signal.throwIfAborted();const staging=join(directory,`.native-window-${randomUUID()}`);await mkdir(staging,{mode:0o700});
 try{const pngPath=join(staging,"window.png"),axPath=join(staging,"window.ax.json");
  const windowId=await runner(binary,[String(pid),editWitness,pngPath,axPath,expectedWindowId],signal);if(!/^[1-9][0-9]*$/.test(windowId))throw new NativeWindowCaptureError("invalid-result");if(windowId!==expectedWindowId)throw new NativeWindowCaptureError("window-mismatch");
  const sizes=await Promise.all([lstat(pngPath),lstat(axPath)]);if(sizes.some((s,i)=>!s.isFile()||s.isSymbolicLink()||s.nlink!==1||s.size<1||s.size>(i===0?33554432:4194304)))throw new NativeWindowCaptureError("invalid-artifacts");const[png,ax]=await Promise.all([readFile(pngPath),readFile(axPath)]);if(png.length<8||png.length>33554432||!png.subarray(0,8).equals(Buffer.from([137,80,78,71,13,10,26,10]))||ax.length>4194304)throw new NativeWindowCaptureError("invalid-artifacts");const tree=JSON.parse(ax.toString("utf8"));if(!Array.isArray(tree.nodes)||!tree.nodes.length||!JSON.stringify(tree).includes(editWitness))throw new NativeWindowCaptureError("witness-missing");
  const observation:NativeWindowObservationV1={version:1,pid,stateScopeId,spaceId,documentId,windowId,editWitness,screenshotSha256:hash(png),accessibilitySha256:hash(ax)};const evidencePath=join(staging,"evidence.json");await writeFile(evidencePath,JSON.stringify(observation),{flag:"wx",mode:0o600});signal.throwIfAborted();
  const lock=join(directory,`.native-window-${ordinal}.lock`),published:string[]=[];await mkdir(lock);try{const files=[[pngPath,`window-${ordinal}.png`],[axPath,`window-${ordinal}.ax.json`],[evidencePath,`evidence-${ordinal}.json`]];for(const[,dest]of files){try{await lstat(join(directory,dest));throw new NativeWindowCaptureError("evidence-exists");}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}}for(const[source,dest]of files){signal.throwIfAborted();const target=join(directory,dest);await rename(source,target);published.push(target);}}catch(error){await Promise.all(published.map(path=>rm(path,{force:true})));throw error;}finally{await rm(lock,{recursive:true,force:true});}return observation;
 }finally{await rm(staging,{recursive:true,force:true});}
}};}
