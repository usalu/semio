/** 📁️ Page-owned staged file delivery; the caller retains actor authority. */
import {admitSegmentedDownloadChunk,SEGMENTED_DOWNLOAD_CONTRACT} from "@semio-tech/framework/actor/shard-client";
import {createBufferedDownloadSink,type SegmentedDownloadSink} from "../../../../🧱️elements/📤️SegmentedDownload/🟦️.ts";

type Selection={name:string;createWritable():Promise<{write(bytes:Uint8Array):Promise<void>;close():Promise<void>;abort(reason?:unknown):Promise<void>}>};
type Session={sink?:SegmentedDownloadSink;state:"opening"|"open"|"sealed"|"committing";bytes:number;total:number;mode:"picker"|"download";pending?:Promise<unknown>;openingDone?:Promise<void>;commitDone?:Promise<void>;retireDone?:Promise<void>;cancelled:boolean};
const safeName=(name:unknown):name is string=>typeof name==="string"&&name.length>0&&name.length<=128&&!/[\\/\x00-\x1f\x7f]/u.test(name)&&name!=="."&&name!=="..";
const suffix=(name:string)=>name.match(/\.[a-z0-9]+$/iu)?.[0].toLowerCase();

/** 🪪️ Creates exact, one-use delivery tokens with a separate byte-count seal and commit. */
export function createWgpuFileSaveDoor(deliver:(filename:string,blob:Blob)=>void){
 const sessions=new Map<string,Session>();let disposed=false;let retirement:Promise<void>|undefined;
 const retired=()=>new Error("wgpu-file-save.retired");
 const get=(token:string)=>{const s=sessions.get(token);if(!s||s.cancelled)throw retired();return s;};
 const retire=(token:string,reason:unknown):Promise<void>=>{const s=sessions.get(token);if(!s)return Promise.reject(retired());if(s.state==="committing")return s.commitDone!.then(()=>sessions.get(token)===s?retire(token,reason):undefined);if(s.retireDone)return s.retireDone;s.cancelled=true;const pending=(async()=>{await (s.openingDone??s.pending)?.catch(()=>{});if(s.sink)await s.sink.abort(reason);sessions.delete(token);})();s.retireDone=pending;return pending.finally(()=>{s.retireDone=undefined;});};
 return {
  begin:async(filename:string,mimeType:string,total:number,mode:"picker"|"download",signal?:AbortSignal)=>{
   signal?.throwIfAborted();if(disposed)throw retired();if(sessions.size>=4)throw Error("wgpu-file-save.capacity");
   if(!safeName(filename)||!suffix(filename)||typeof mimeType!=="string"||mimeType.length===0||mimeType.length>128||!Number.isSafeInteger(total)||total<0||total>SEGMENTED_DOWNLOAD_CONTRACT.maximumTotalBytes||mode!=="picker"&&mode!=="download")throw Error("wgpu-file-save.invalid");
   const done=Promise.withResolvers<void>();const token=crypto.randomUUID(),s:Session={state:"opening",bytes:0,total,mode,cancelled:false,openingDone:done.promise};if(sessions.has(token))throw Error("wgpu-file-save.token-collision");sessions.set(token,s);const cancel=()=>{s.cancelled=true;};signal?.addEventListener("abort",cancel,{once:true});
   try{
    let name=filename;
    if(mode==="picker"){
     const picker=(globalThis as typeof globalThis & {showSaveFilePicker?:(options:unknown)=>Promise<Selection>}).showSaveFilePicker;if(!picker)throw Error("wgpu-file-save.picker-unavailable");
     const selecting=picker.call(globalThis,{suggestedName:filename,types:[{description:filename,accept:{[mimeType]:[suffix(filename)!]}}]});s.pending=selecting;const file=await selecting;if(s.cancelled||disposed)throw retired();if(!safeName(file.name)||suffix(file.name)!==suffix(filename))throw Error("wgpu-file-save.selected-extension");name=file.name;
     const opening=file.createWritable();s.pending=opening;const writable=await opening;s.sink={write:bytes=>writable.write(bytes),close:()=>writable.close(),abort:reason=>writable.abort(reason)};
    }else s.sink=createBufferedDownloadSink(filename,mimeType,deliver);
    if(s.cancelled||disposed){await s.sink.abort(retired());s.sink=undefined;throw retired();}s.pending=undefined;s.state="open";return {token,name};
   }catch(error){if(!s.sink)sessions.delete(token);throw error;}finally{signal?.removeEventListener("abort",cancel);s.pending=undefined;s.openingDone=undefined;done.resolve();}
  },
  write:async(token:string,bytes:Uint8Array,signal?:AbortSignal)=>{signal?.throwIfAborted();const s=get(token);if(s.state!=="open"||s.pending||!s.sink)throw Error("wgpu-file-save.state");const chunk=admitSegmentedDownloadChunk(bytes);if(!chunk||s.bytes+chunk.byteLength>s.total)throw Error("wgpu-file-save.extent");try{s.pending=s.sink.write(chunk);await s.pending;signal?.throwIfAborted();if(s.cancelled)throw retired();s.bytes+=chunk.byteLength;}catch(error){s.pending=undefined;if(sessions.get(token)===s){try{await retire(token,error);}catch(retirement){throw new AggregateError([error,retirement],"wgpu-file-save.retirement-failed");}}throw error;}finally{s.pending=undefined;}},
  seal:(token:string)=>{const s=get(token);if(s.state!=="open"||s.pending||s.bytes!==s.total)throw Error("wgpu-file-save.extent");s.state="sealed";return {state:"sealed",bytes:s.bytes};},
  commit:async(token:string)=>{const s=get(token);if(s.state!=="sealed"||s.pending||!s.sink)throw Error("wgpu-file-save.state");const done=Promise.withResolvers<void>();s.commitDone=done.promise;s.state="committing";try{s.pending=s.sink.close();await s.pending;return {state:s.mode==="picker"?"saved":"download-requested"};}catch(error){try{await s.sink.abort(error);}catch(abortError){s.cancelled=true;s.state="open";throw new AggregateError([error,abortError],"wgpu-file-save.retirement-failed");}throw error;}finally{if(!s.cancelled)sessions.delete(token);s.pending=undefined;done.resolve();}},
  abort:(token:string)=>{const s=sessions.get(token);if(!s)throw retired();if(s.state==="committing")throw Error("wgpu-file-save.committing");return retire(token,Error("wgpu-file-save.cancelled"));},
  dispose:()=>{if(retirement)return retirement;disposed=true;retirement=Promise.allSettled([...sessions.keys()].map(token=>retire(token,retired()))).then(results=>{const failed=results.filter((result):result is PromiseRejectedResult=>result.status==="rejected");if(failed.length)throw new AggregateError(failed.map(result=>result.reason),"wgpu-file-save.retirement-failed");}).catch(error=>{retirement=undefined;throw error;});return retirement;},
 };
}
