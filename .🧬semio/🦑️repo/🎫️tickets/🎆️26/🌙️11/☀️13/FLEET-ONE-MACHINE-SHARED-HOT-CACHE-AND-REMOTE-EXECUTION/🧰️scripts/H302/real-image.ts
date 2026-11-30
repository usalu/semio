/** H302: real small cache image proof of the reclaim record. usage (cwd = checkout): bun real-image.ts <proof-dir> ; prints one JSON row; the scratch image is detached and deleted on every exit. */
import {lstatSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,statfsSync,writeFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {spawnSync} from "node:child_process";
const proof=resolve(process.argv[2]!),root=process.cwd(),MiB=1048576;
const S=join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image");
const {purgeScratchImageV1,guardScratchImageV1}=await import(join(root,process.argv[3]!,"scratch-image.ts"));
const {createNativeImageVolumeSilenceSeedV1,nativeImageSeededCreateArgumentsV1}=await import(join(S,"🤫️silence/🟦️.ts"));
const {nativeImageSparseGrowArgumentsV1}=await import(join(S,"🪶️sparse/🟦️.ts"));
const {nativeImageHdiutilProgramV1}=await import(join(S,"🛠️hdiutil/🟦️.ts"));
const {createNativeImageDarwinReclaimPortV1,reclaimNativeImageV1}=await import(join(S,"♻️reclaim/🟦️.ts"));
const {writeReclaimRecordV1,readReclaimRecordV1,reclaimedAfterBytesV1,reclaimRecordFileV1}=await import(join(proof,"g42/🟦️.ts"));
const {nativeImageRotationV1}=await import(join(proof,"g4/🟦️.ts"));
const env={PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"};
const run=(program:string,args:string[])=>{const row=spawnSync(program,args,{encoding:"utf8",env});if(row.status!==0)throw Error(program+" "+args.join(" ")+": "+row.stderr);return row.stdout;};
const free=()=>{const row=statfsSync(tmpdir());return Number(row.bavail)*row.bsize;};
const scratch=realpathSync(mkdtempSync(join(tmpdir(),"h302-img-"))),directory=join(scratch,"b","n"),mount=join(directory,"m"),image=join(directory,"fixed.dmg"),seed=createNativeImageVolumeSilenceSeedV1();
const release=guardScratchImageV1(scratch);
try{
 mkdirSync(mount,{recursive:true});mkdirSync(join(scratch,"b","c"));
 const capacity=512*MiB;
 run(nativeImageHdiutilProgramV1,nativeImageSeededCreateArgumentsV1(capacity,image,seed.directory));const grow=nativeImageSparseGrowArgumentsV1(capacity,image);if(grow)run(nativeImageHdiutilProgramV1,grow);
 writeFileSync(join(directory,"image.json"),JSON.stringify({version:1,maximumPhysicalBytes:capacity}));
 const hostFresh=free(),alloc=()=>lstatSync(image).blocks*512,row:Record<string,unknown>={capacity,allocatedFresh:alloc()};
 run(nativeImageHdiutilProgramV1,["attach","-nobrowse","-noautoopen","-mountpoint",mount,image]);
 try{writeFileSync(join(mount,"payload"),Buffer.alloc(256*MiB,7));run("/bin/sync",[]);row.allocatedFilled=alloc();rmSync(join(mount,"payload"));run("/bin/sync",[]);}finally{run(nativeImageHdiutilProgramV1,["detach",mount]);}
 const stale=alloc(),hostStale=free();row.allocatedStale=stale;
 const facts={capacityBytes:capacity,allocatedBytes:stale,hostFreeBytes:hostStale,hostReserveBytes:0};
 row.verdictBefore=nativeImageRotationV1("darwin",facts);
 const started=Date.now(),outcome=await reclaimNativeImageV1(createNativeImageDarwinReclaimPortV1({image,cwd:directory,run:async(program:string,args:string[])=>run(program,args)}),{check:()=>{}});
 const hostAfter=free();Object.assign(row,{allocatedAfter:alloc(),beforeBytes:outcome.beforeBytes,afterBytes:outcome.afterBytes,settled:outcome.settled,hostFreeFresh:hostFresh,hostFreeStale:hostStale,hostFreeAfter:hostAfter,hostReturnedBytes:hostAfter-hostStale,seconds:(Date.now()-started)/1000});
 const written=writeReclaimRecordV1(directory,{version:1,atMs:Date.now(),outcome:outcome.settled?"reclaimed":"unsettled",beforeBytes:Math.round(outcome.beforeBytes),afterBytes:Math.round(outcome.afterBytes),durationMs:Date.now()-started,capacityBytes:capacity});
 const record=readReclaimRecordV1(directory),after=reclaimedAfterBytesV1(record,capacity,Date.now());
 row.recordWritten=written;row.recordRead=record!==undefined;row.reclaimedAfterBytes=after;row.imageFolder=readdirSync(directory).sort();row.controlFolder=readdirSync(join(scratch,"b","c"));row.recordFile=reclaimRecordFileV1(directory).slice(scratch.length);
 row.verdictAfter=nativeImageRotationV1("darwin",{...facts,allocatedBytes:alloc(),hostFreeBytes:hostAfter,...after===undefined?{}:{reclaimedAfterBytes:after}});
 row.attached=run(nativeImageHdiutilProgramV1,["info"]).includes(image);
 console.log("H302-REAL "+JSON.stringify(row));
}finally{seed.dispose();release();purgeScratchImageV1(scratch);}
console.log("H302-LEFT "+run(nativeImageHdiutilProgramV1,["info"]).includes("h302-img-"));
