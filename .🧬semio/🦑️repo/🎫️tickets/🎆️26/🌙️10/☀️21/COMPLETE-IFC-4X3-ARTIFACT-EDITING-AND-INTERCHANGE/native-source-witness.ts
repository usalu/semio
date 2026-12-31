/** 🧾 Byte-equality and parser witness; mounted export custody remains with the owners. */
import {createHash} from "node:crypto";
import {requireCreatedWallReadbackV1} from "./ifc-created-roundtrip-oracle";
import type {CreatedWallExpectedV1,CreatedWallObservationV1} from "./ifc-created-roundtrip-oracle";

export type NativeSourceBytesV1=Readonly<{bytes:Uint8Array;sha256:string}>;
export interface NativeSourceOracleV1 {
  inspect(bytes:Uint8Array,expected:CreatedWallExpectedV1,signal:AbortSignal):Promise<CreatedWallObservationV1>;
}
const limit=16*1024*1024;
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

/** 🔗 Checks two owner-supplied byte snapshots against their digests and independent parser observations. */
export async function witnessNativeSourcesV1(expected:CreatedWallExpectedV1,a:NativeSourceBytesV1,b:NativeSourceBytesV1,oracle:NativeSourceOracleV1,caller:AbortSignal,timeoutMs=30_000) {
  if(!Number.isSafeInteger(timeoutMs) || timeoutMs<1 || timeoutMs>30_000) throw Error("source.deadline");
  if(!(a.bytes instanceof Uint8Array) || !(b.bytes instanceof Uint8Array) || !a.bytes.length || !b.bytes.length || a.bytes.length>limit || b.bytes.length>limit) throw Error("source.size");
  if(!/^[0-9a-f]{64}$/.test(a.sha256) || !/^[0-9a-f]{64}$/.test(b.sha256)) throw Error("source.digest");
  const signal=AbortSignal.any([caller,AbortSignal.timeout(timeoutMs)]), deadline=performance.now()+timeoutMs, held=structuredClone(expected), aDigest=a.sha256, bDigest=b.sha256;
  const check=()=>{signal.throwIfAborted();if(performance.now()>=deadline) throw Error("source.deadline");};
  check();
  const self={...held,type:"IFCWALL",matches:1};
  requireCreatedWallReadbackV1(held,self,self);
  const first=Uint8Array.from(a.bytes),second=Uint8Array.from(b.bytes);
  try {
    if(hash(first)!==aDigest || hash(second)!==bDigest || aDigest!==bDigest || first.length!==second.length || !first.every((value,index)=>value===second[index])) throw Error("source.digest");
    check();
    const inspect=(bytes:Uint8Array)=>new Promise<CreatedWallObservationV1>((resolve,reject)=>{
      const abort=()=>{signal.removeEventListener("abort",abort);reject(signal.reason)};
      signal.addEventListener("abort",abort,{once:true});
      if(signal.aborted) abort();
      else void Promise.resolve().then(()=>oracle.inspect(bytes,held,signal)).then(resolve,reject).finally(()=>signal.removeEventListener("abort",abort));
    });
    const one=await inspect(first);check();
    const two=await inspect(second);check();
    requireCreatedWallReadbackV1(held,one,two);
    if(hash(first)!==aDigest || hash(second)!==bDigest) throw Error("source.digest");
    check();
    return {sha256:aDigest,size:first.length,wall:structuredClone(held)};
  } finally {first.fill(0);second.fill(0);}
}
