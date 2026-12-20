import {RETAINED_RUST_WORKER_SUBMISSION_MAXIMUM_V1} from "./📥️request.ts";
import {runRetainedRustWorkerSubmissionV1} from "./📤️complete.ts";

/** 📨️ Runs the bounded submission while its parent keeps the input pipe open. */
export async function runRetainedRustWorkerStdinV1(workspace:string,implementationDigest:string){
 const input=process.stdin,control=new AbortController();
 const stop=()=>control.abort();
 const buffer=Buffer.alloc(RETAINED_RUST_WORKER_SUBMISSION_MAXIMUM_V1+4);
 let bytes=0,expected=0;
 const {promise,resolve,reject}=Promise.withResolvers<Uint8Array>();
 const receive=(chunk:Buffer)=>{
  if(chunk.byteLength>buffer.byteLength-bytes||expected>0&&bytes+chunk.byteLength>expected){
   reject(Error("Bounded retained Rust worker submission required"));
   stop();
   return;
  }
  bytes+=chunk.copy(buffer,bytes);
  if(expected===0&&bytes>=4){
   expected=4+buffer.readUInt32BE(0);
   if(expected<5||expected>buffer.byteLength||bytes>expected){
    reject(Error("Bounded retained Rust worker submission required"));
    stop();
    return;
   }
  }
  if(expected>0&&bytes===expected)resolve(buffer.subarray(4,bytes));
 };
 const closed=()=>{stop();reject(Error("Retained Rust worker input closed"));};
 input.on("data",receive).once("end",closed).once("error",closed);
 process.once("SIGTERM",closed);
 try{
  return await runRetainedRustWorkerSubmissionV1(workspace,await promise,implementationDigest,control.signal);
 }finally{
  input.off("data",receive).off("end",closed).off("error",closed).pause();
  process.off("SIGTERM",closed);
 }
}
