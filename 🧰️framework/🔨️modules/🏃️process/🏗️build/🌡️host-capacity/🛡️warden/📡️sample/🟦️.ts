import {isHostCapacityV1,type HostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";
import {parseDarwinCountersV1,parseLinuxCountersV1,readHostSampleV1,type HostProbeV1} from "../../📡️sampling/🟦️.ts";
import {systemWindowsMemoryPortV1} from "../../🪟️native-memory/🟦️.ts";

type CounterEvidenceV1=Readonly<{platform:string;text?:string|null;known?:boolean;available?:number;commit?:number;total?:number;limit?:number}>;
/** 🌡️ Accepts only a complete platform availability counter, never the sampler's display fallback. */
export function observedWardenCounterV1(input:CounterEvidenceV1):boolean{
 if(input.platform==="darwin"){
  const text=input.text??"",page=/page size of (\d+) bytes/u.exec(text),names=["Pages free","Pages inactive","Pages speculative","File-backed pages","Pages purgeable"];
  if(page===null||!Number.isSafeInteger(Number(page[1]))||Number(page[1])<=0||!names.every(name=>new RegExp(`^${name}:\\s+\\d+\\.$`,"mu").test(text)))return false;
  const available=parseDarwinCountersV1(text,"","").availableBytes;return available!==null&&Number.isSafeInteger(available)&&available>=0;
 }
 if(input.platform==="linux"){
  const text=input.text??"",total=/^MemTotal:\s+(\d+) kB$/mu.exec(text),available=parseLinuxCountersV1(text,"",null,{limit:null,room:null}).availableBytes;
  return total!==null&&available!==null&&Number.isSafeInteger(available)&&available>=0&&Number.isSafeInteger(Number(total[1])*1024)&&available<=Number(total[1])*1024;
 }
 if(input.platform==="win32")return input.known===true&&[input.available,input.commit,input.total,input.limit].every(value=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=0)&&input.available!<=input.total!&&input.commit!<=input.limit!;
 return false;
}

/** 🧾️ Captures provenance from the exact raw platform query used by the canonical sample. */
export async function readWardenHostSampleV1(policy:HostCapacityPolicyV1,probe:HostProbeV1,previous?:Readonly<{atMs:number;swappedOutMegabytes:number|null}>,now:()=>number=Date.now,environment:Readonly<Record<string,string|undefined>>=process.env,options:Readonly<{skipsAttachedImages?:boolean}>={}){
 let raw:CounterEvidenceV1={platform:probe.platform};
 const windows=probe.platform==="win32"?(probe.windows??systemWindowsMemoryPortV1()):undefined;
 const tracked:HostProbeV1={...probe,...options.skipsAttachedImages?{attachedImages:async()=>null}:{},run:async(command,args,signal)=>{const text=await probe.run(command,args,signal);if(probe.platform==="darwin"&&command==="vm_stat")raw={platform:probe.platform,text};return text;},read:async path=>{const text=await probe.read(path);if(probe.platform==="linux"&&path==="/proc/meminfo")raw={platform:probe.platform,text};return text;},...windows===undefined?{}:{windows:{...windows,memory:()=>{const facts=windows.memory();raw=facts.known?{platform:probe.platform,known:true,available:facts.availableBytes,commit:facts.commitAvailableBytes,total:facts.totalBytes,limit:facts.commitLimitBytes}:{platform:probe.platform,known:false};return facts;}}}};
 const record=await readHostSampleV1(policy,tracked,previous,now,environment),host=record.host;
 return {record,evidence:{atMs:host.atMs,availableObserved:host.counters!=="partial"&&isHostCapacityV1("Host",host)&&observedWardenCounterV1(raw)}};
}
