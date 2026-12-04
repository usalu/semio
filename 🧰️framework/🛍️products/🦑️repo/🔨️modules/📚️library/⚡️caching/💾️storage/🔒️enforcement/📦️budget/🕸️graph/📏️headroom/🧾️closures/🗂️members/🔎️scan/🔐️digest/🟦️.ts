import {spawn} from "node:child_process";
import {lstatSync} from "node:fs";
import {createInterface} from "node:readline";
import {profilePhaseV1} from "../../../../../../../../../../🏗️build/⏱️profile/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧾️ A completed physical read or the reason the indexed bytes cannot be used. */
export type PhysicalGraphDigestV1 =
  | {status:"hashed";digest:string}
  | {status:"missing"} | {status:"stale"} | {status:"refused"};

const policy=schema.definitions.Protocol.const;
const failure="Graph verification reader failed / Graph-Prüfleser fehlgeschlagen";

/** 🔌️ Holds one read-only native process for the graph image's verification lifetime. */
export async function withNativeGraphDigestV1<T>(
  root:string,signal:AbortSignal,body:(digest:(path:string,stamp:string|null)=>Promise<PhysicalGraphDigestV1>)=>Promise<T>,
  executable=process.env[policy.environment],
):Promise<T|undefined> {
  if(!executable)return undefined;
  return profilePhaseV1("cache.verify.native-digests",()=>runReader(executable,root,signal,body));
}

async function runReader<T>(
  executable:string,root:string,signal:AbortSignal,body:(digest:(path:string,stamp:string|null)=>Promise<PhysicalGraphDigestV1>)=>Promise<T>,
):Promise<T> {
  signal.throwIfAborted();
  const image=lstatSync(root,{bigint:true});
  if(!image.isDirectory())throw Error(failure);
  const identity={device:image.dev.toString(),index:image.ino.toString()};
  const child=spawn(executable,[policy.argument],{stdio:["pipe","pipe","ignore"],windowsHide:true});
  const lines=createInterface({input:child.stdout,crlfDelay:Infinity});
  const iterator=lines[Symbol.asyncIterator]();
  const exit=new Promise<number|null>(resolve=>{
    child.once("error",()=>resolve(null));
    child.once("close",code=>resolve(code));
  });
  const stop=()=>{child.stdin.destroy();child.kill();};
  signal.addEventListener("abort",stop,{once:true});
  if(signal.aborted)stop();
  const exchange=async(request:object)=>{
    signal.throwIfAborted();
    const line=JSON.stringify(request)+"\n";
    if(Buffer.byteLength(line)>policy.maximumFrameBytes)throw Error(failure);
    try {
      await new Promise<void>((complete,refuse)=>child.stdin.write(line,error=>error?refuse(error):complete()));
      const next=await iterator.next();
      signal.throwIfAborted();
      if(next.done||Buffer.byteLength(next.value)>policy.maximumFrameBytes)throw Error(failure);
      return JSON.parse(next.value);
    } catch(error) {
      signal.throwIfAborted();
      throw Error(failure,{cause:error});
    }
  };
  child.stdin.on("error",()=>{});
  try {
    const ready=await exchange({version:1,root,identity});
    if(ready?.version!==1||Object.keys(ready).length!==1)throw Error(failure);
    const result=await body(async(path,stamp)=>{
      const response=await exchange({path,stamp});
      if(response?.status==="hashed"&&Object.keys(response).length===2&&typeof response.digest==="string"&&/^[0-9a-f]{64}$/u.test(response.digest))return response;
      if(["missing","stale","refused"].includes(response?.status)&&Object.keys(response).length===1)return response;
      throw Error(failure);
    });
    child.stdin.end();
    if(await exit!==0&&!signal.aborted)throw Error(failure);
    return result;
  } finally {
    signal.removeEventListener("abort",stop);
    lines.close();
    if(child.exitCode===null&&child.signalCode===null)stop();
    await exit;
  }
}
