import {Session} from "node:inspector/promises";
import {mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🔬️ The declared names and bounds of the profile request.
 * @see ../🧬️schema/🔣️.json `Profile` */
export const PROFILE_POLICY_V1=schema.definitions.Profile.const;
/** 📝️ A request for a CPU profile of `seconds` seconds, shaped by `ProfileRequest` of the schema. */
export type ProfileRequestV1=Readonly<{version:1;id:string;seconds:number}>;
/** 📬️ The answer, shaped by `ProfileResult` of the schema: the words are in both languages. */
export type ProfileResultV1=Readonly<{version:1;id:string;state:"done"|"failed";message:string}>;
/** 🎞️ Samples the CPU of this process for `seconds` and returns the profile (a replaceable seam for tests). */
export type ProfileCaptureV1=(seconds:number,signal?:AbortSignal)=>Promise<unknown>;

const idPattern=new RegExp(schema.definitions.ProfileRequest.properties.id.pattern,"u");

/** 🔍️ Reads a request: `undefined` unless it is exactly a version 1 object with a valid id and a whole number of seconds within the maximum. */
export function parseProfileRequestV1(text:string):ProfileRequestV1|undefined{
 let value:unknown;
 try{value=JSON.parse(text);}catch{return undefined;}
 if(typeof value!=="object"||value===null||Array.isArray(value))return undefined;
 const row=value as Record<string,unknown>;
 if(Object.keys(row).sort().join()!=="id,seconds,version"||row.version!==1||typeof row.id!=="string"||!idPattern.test(row.id))return undefined;
 if(typeof row.seconds!=="number"||!Number.isInteger(row.seconds)||row.seconds<1||row.seconds>PROFILE_POLICY_V1.maximumSeconds)return undefined;
 return {version:1,id:row.id,seconds:row.seconds};
}

const pause=(milliseconds:number,signal?:AbortSignal):Promise<void>=>new Promise(resolve=>{
 if(signal?.aborted)return resolve();
 const done=():void=>{clearTimeout(timer);signal?.removeEventListener("abort",done);resolve();};
 const timer=setTimeout(done,milliseconds);timer.unref?.();
 signal?.addEventListener("abort",done,{once:true});
});

/** 🎞️ The CPU sampler of the runtime inspector. */
export const captureCpuProfileV1:ProfileCaptureV1=async(seconds,signal)=>{
 const session=new Session();
 session.connect();
 try{
  await session.post("Profiler.enable");
  await session.post("Profiler.start");
  await pause(seconds*1000,signal);
  return (await session.post("Profiler.stop")).profile;
 }finally{session.disconnect();}
};

/** 🔬️ Answers one waiting request in `directory` (`.cache/f`): takes the request file by renaming it, samples, and writes the profile and the result under `profiles/`. `undefined` when no request waits. */
export async function profileOnceV1(directory:string,signal?:AbortSignal,capture:ProfileCaptureV1=captureCpuProfileV1):Promise<ProfileResultV1|undefined>{
 const request=join(directory,PROFILE_POLICY_V1.requestFile),taking=`${request}.${process.pid}.taking`;
 try{await rename(request,taking);}catch{return undefined;}
 const text=await readFile(taking,"utf8").catch(()=>"");
 await rm(taking,{force:true});
 const parsed=parseProfileRequestV1(text),output=join(directory,PROFILE_POLICY_V1.directory);
 await mkdir(output,{recursive:true});
 if(parsed===undefined){
  const result:ProfileResultV1={version:1,id:"invalid",state:"failed",message:"The profile request is not a valid ProfileRequest. / Die Profilanfrage ist keine gültige ProfileRequest."};
  await writeFile(join(output,"invalid.json"),JSON.stringify(result));
  return result;
 }
 let result:ProfileResultV1;
 try{
  const profile=await capture(parsed.seconds,signal);
  await writeFile(join(output,`${parsed.id}.cpuprofile`),JSON.stringify(profile));
  result={version:1,id:parsed.id,state:"done",message:`Profile of ${parsed.seconds} s written. / Profil von ${parsed.seconds} s geschrieben.`};
 }catch(error){
  result={version:1,id:parsed.id,state:"failed",message:`The profile failed: ${error instanceof Error?error.message:String(error)}. / Das Profil schlug fehl: ${error instanceof Error?error.message:String(error)}.`};
 }
 await writeFile(join(output,`${parsed.id}.json`),JSON.stringify(result));
 return result;
}

/** 👁️ Watches `directory` (`.cache/f`) for profile requests until `signal` aborts; it never throws and never keeps the process alive. */
export function watchProfileRequestV1(directory:string,signal:AbortSignal,capture:ProfileCaptureV1=captureCpuProfileV1,pollMilliseconds:number=PROFILE_POLICY_V1.pollMilliseconds):Promise<void>{
 return (async()=>{
  while(!signal.aborted){
   await profileOnceV1(directory,signal,capture).catch(()=>undefined);
   await pause(pollMilliseconds,signal);
  }
 })();
}
