import {lstat,opendir} from "node:fs/promises";
import {join} from "node:path";
import policy from "./🧬️schema.json" with {type:"json"};

/** 📈️ What one look at the install and cache directories saw: entries, bytes of files and the newest modification time (the newest time moves for every write, even when a cap stops the count). */
export type InstallGrowthSampleV1=Readonly<{entries:number;bytes:number;newestMs:number}>;

/** 📈️ Counts the entries below `roots` (bounded by entries and depth, never following links) without reading any file.
 * @see ./🧪️tests/🟦️.ts the independent oracle in Python */
export async function sampleInstallGrowthV1(roots:readonly string[],limits:Readonly<{maximumEntries?:number;maximumDepth?:number}>={}):Promise<InstallGrowthSampleV1>{
 const maximumEntries=limits.maximumEntries??policy.const.maximumEntries,maximumDepth=limits.maximumDepth??policy.const.maximumDepth;
 let entries=0,bytes=0,newestMs=0;
 const walk=async(directory:string,depth:number):Promise<void>=>{
  let handle;
  try{handle=await opendir(directory);}catch{return;}
  try{
   for await(const entry of handle){
    if(entries>=maximumEntries)return;
    entries++;
    const path=join(directory,entry.name);
    try{
     const facts=await lstat(path);
     newestMs=Math.max(newestMs,facts.mtimeMs);
     if(facts.isFile())bytes+=facts.size;
     else if(facts.isDirectory()&&depth<maximumDepth)await walk(path,depth+1);
    }catch{}
   }
  }catch{}
 };
 for(const root of roots)await walk(root,1);
 return Object.freeze({entries,bytes,newestMs:Math.floor(newestMs)});
}

/** 📈️ The text of a sample that changes whenever anything was written: it names the growth of the installer, not its output. */
export const installGrowthResourceV1=(label:string,sample:InstallGrowthSampleV1):string=>`dependencies:install:${label}:${sample.entries}:${sample.bytes}:${Math.floor(sample.newestMs/1000)}`;

/** 📈️ Samples every beat while a silent installer runs and publishes only a changed sample, so a stalled install shows no activity and a progressing one never looks idle. A sample still running at the next beat is not stacked; a failed publish is dropped (cancellation arrives through the signal of the lease).
 * @see ./🧪️tests/🟦️.ts */
export function startInstallGrowthV1(input:Readonly<{label:string;sample:()=>Promise<InstallGrowthSampleV1>;publish:(resource:string)=>Promise<void>|void;intervalMilliseconds?:number;setTimer?:(run:()=>void,milliseconds:number)=>unknown;clearTimer?:(timer:unknown)=>void}>):Readonly<{stop():void}>{
 const set=input.setTimer??((run,milliseconds)=>setInterval(run,milliseconds)),clear=input.clearTimer??(timer=>clearInterval(timer as ReturnType<typeof setInterval>));
 let last="",busy=false,stopped=false;
 const tick=():void=>{
  if(busy||stopped)return;
  busy=true;
  void input.sample().then(async sample=>{
   const resource=installGrowthResourceV1(input.label,sample);
   if(stopped||resource===last)return;
   last=resource;await input.publish(resource);
  }).catch(()=>undefined).finally(()=>{busy=false;});
 };
 const timer=set(tick,input.intervalMilliseconds??policy.const.intervalMilliseconds);
 (timer as {unref?():void}|undefined)?.unref?.();
 tick();
 return Object.freeze({stop(){stopped=true;clear(timer);}});
}
