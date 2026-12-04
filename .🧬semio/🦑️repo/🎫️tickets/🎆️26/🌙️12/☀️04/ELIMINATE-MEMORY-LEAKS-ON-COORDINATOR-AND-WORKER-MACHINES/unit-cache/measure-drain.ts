/** 📏️ Measures the memory of one fleet upload drainer over rounds of uploads: `bun measure-drain.ts <out-dir> <units> <megabytes> <rounds>` (`MEASURE_UPLOADER` names another uploader module, the baseline); starts a local remote cache server in this process's child, spools `units` fresh units of `megabytes` incompressible bytes per round, drains them with `drainUploadsV1` and prints one JSON row per round (rss, peak rss, JSC heap, external). */
import {spawn} from "node:child_process";
import {randomBytes} from "node:crypto";
import {appendFileSync,mkdirSync,mkdtempSync,realpathSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
const unitCache="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache";
const {publishUnitV1}=await import(unitCache+"/💾️store/🟦️.ts");
const {drainUploadsV1,enqueueUploadV1}=await import(process.env.MEASURE_UPLOADER||unitCache+"/🛰️fleet/📤️uploader/🟦️.ts");
const [out,unitsText,megabytesText,roundsText]=process.argv.slice(2);
const units=Number(unitsText??8),megabytes=Number(megabytesText??64),rounds=Number(roundsText??4);
mkdirSync(out!,{recursive:true});
const base=realpathSync(mkdtempSync(join(out!,"drain-"))),cas=join(base,"cas"),root=join(base,"cache"),work=join(base,"out");
mkdirSync(work,{recursive:true});process.env.SEMIO_CAS_ROOT=cas;
const server=spawn(process.execPath,[join(import.meta.dir,"serve-cache.ts"),join(base,"server")],{stdio:["ignore","pipe","inherit"]});
const url=await new Promise<string>(done=>server.stdout!.on("data",(chunk:Buffer)=>done(chunk.toString().trim())));
const environment={SEMIO_REMOTE_CACHE_ENDPOINT:url,SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"w-token",SEMIO_CAS_ROOT:cas};
const platform={version:1,os:"darwin",arch:"arm64",host:"h",rustc:"3".repeat(64),toolchain:"",linker:"",cpu:""};
let peak=0;const sampler=setInterval(()=>{peak=Math.max(peak,process.memoryUsage().rss);},20);
try{
 for(let round=0;round<rounds;round++){
  for(let index=0;index<units;index++){
   const name=`r${round}u${index}`,rlib=join(work,`lib${name}.rlib`),dep=join(work,`${name}.d`);
   writeFileSync(rlib,"");for(let chunk=0;chunk<megabytes;chunk++)appendFileSync(rlib,randomBytes(1048576));writeFileSync(dep,`${dep}: ${work}/lib.rs\n`);
   const localKey=randomBytes(32).toString("hex"),key=randomBytes(32).toString("hex");
   if(!publishUnitV1(root,{key:localKey,crate:name,cwd:work,outDir:work,laneRoot:undefined,outputs:[rlib,dep],stdout:"",stderr:"",stampDirectory:undefined}))throw Error("publish failed");
   if(!enqueueUploadV1(root,{version:1,key,localKey,slot:"2".repeat(64),crate:name,cwd:work,workspace:null,laneRoot:null,owner:"t:1:aa",claimed:false,costMs:1,platform,queuedMs:Date.now()}))throw Error("enqueue failed");
  }
  Bun.gc(true);peak=0;
  const result=await drainUploadsV1(root,environment,{idleMilliseconds:0});
  const before=process.memoryUsage(),heap=heapStats();
  Bun.gc(true);await Bun.sleep(300);const after=process.memoryUsage();
  console.log(JSON.stringify({round,result,peakRssMb:Math.round(peak/1048576),rssMb:Math.round(before.rss/1048576),heapMb:Math.round(heap.heapSize/1048576),arrayBuffersMb:Math.round(before.arrayBuffers/1048576),objects:heap.objectCount,gcRssMb:Math.round(after.rss/1048576),gcArrayBuffersMb:Math.round(after.arrayBuffers/1048576)}));
 }
}finally{clearInterval(sampler);server.kill();}
