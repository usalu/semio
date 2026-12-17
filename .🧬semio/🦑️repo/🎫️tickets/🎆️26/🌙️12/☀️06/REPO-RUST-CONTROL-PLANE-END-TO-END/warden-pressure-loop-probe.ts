import {readdir,readFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const [warden,directory]=process.argv.slice(2);
const {runHostWardenLoopV1}=await import(pathToFileURL(join(warden,"🔁️loop/🟦️.ts")).href);
let tick=0;
const host={totalMegabytes:16384,availableMegabytes:160,swapUsedMegabytes:3200,swapOutMegabytesPerSecond:160,
 compressedMegabytes:4000,pressure:"critical" as const,swapFreeMegabytes:1000,swapVolumeFreeMegabytes:4000};
const result=await runHostWardenLoopV1({
 code:"pressure-proof",doors:[],maxTicks:1,grants:()=>[],waiters:()=>[],platform:"linux",
 ports:{
  directory,sample:async()=>{tick++;return host;},table:async()=>[],signal:()=>{throw Error("unexpected signal");},
  now:()=>90000,write:()=>{},sleep:async()=>{},mode:()=>"observe",
 },
});
if(tick!==1||result.ticks!==1)throw Error("unexpected Warden sample count");
const deadline=performance.now()+2000;
while(performance.now()<deadline){
 const samples=(await readdir(directory)).filter(entry=>entry.startsWith("pressure-checkpoint-"));
 if(samples.length===1){
  try{
   const record=JSON.parse(await readFile(join(directory,samples[0]),"utf8"));
   if(record.host.pressure!=="critical"||record.level!=="danger"||record.code!=="pressure-proof"){
    throw Error("checkpoint lost the decision sample");
   }
   console.log(JSON.stringify(record));
   break;
  }catch(error){if(!(error instanceof SyntaxError))throw error;}
 }
 await Bun.sleep(10);
}
if(performance.now()>=deadline)throw Error("Warden pressure checkpoint not produced");
