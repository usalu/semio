import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,statSync,statfsSync} from "node:fs";
import {hostname,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {guardScratchImageV1,purgeScratchImageV1,sweepScratchImagesV1} from "./scratch-image.ts";

const GIB=2**30,CAP=32*GIB;
const run=(program:string,args:string[],timeoutMs=900000)=>{const result=Bun.spawnSync([program,...args],{stdout:"pipe",stderr:"pipe",timeout:timeoutMs});return{status:result.exitCode,out:String(result.stdout),err:String(result.stderr)};};
const allocated=(path:string):number=>{try{return statSync(path).blocks*512;}catch{return -1;}};
const sleep=(ms:number)=>new Promise<void>(done=>setTimeout(done,ms));
const checkout=(()=>{let d=import.meta.dir;while(!existsSync(join(d,"MODULE.bazel"))&&dirname(d)!==d)d=dirname(d);return d;})();
const gib=(bytes:number):number=>Math.round(bytes/GIB*100)/100;

test.skipIf(process.platform!=="darwin")("census (read only): every cache image of this checkout, its declared size, allocated blocks, used bytes of the mounted volume and what a 32 GiB cap asks of it",()=>{
 const base=join(checkout,".cache","b"),rows:Record<string,unknown>[]=[];
 const images:string[]=[];
 const scan=(directory:string,depth:number)=>{
  if(depth>3)return;
  let entries:string[]=[];try{entries=readdirSync(directory);}catch{return;}
  for(const name of entries.sort()){
   if(name==="m")continue;
   const path=join(directory,name);
   if(/\.(dmg|sparseimage)$/u.test(name)||name==="fixed.dmg"){images.push(path);continue;}
   try{if(statSync(path).isDirectory())scan(path,depth+1);}catch{}
  }
 };
 scan(base,0);
 const host=statfsSync(checkout);
 console.log("H197-CENSUS-HOST "+JSON.stringify({host:hostname(),macOS:run("sw_vers",["-productVersion"]).out.trim(),hostFreeGiB:gib(host.bavail*host.bsize),hostTotalGiB:gib(host.blocks*host.bsize),cap:CAP,images:images.length}));
 for(const image of images){
  const info=statSync(image),mount=join(dirname(image),"m"),row:Record<string,unknown>={image:image.slice(base.length+1),declaredBytes:info.size,declaredGiB:gib(info.size),allocatedBytes:info.blocks*512,allocatedGiB:gib(info.blocks*512),overCap:info.size>CAP};
  try{const volume=statfsSync(mount);const total=volume.blocks*volume.bsize;row.volumeTotalBytes=total;row.volumeUsedBytes=total-volume.bfree*volume.bsize;row.volumeUsedGiB=gib(total-volume.bfree*volume.bsize);row.mounted=run("mount",[]).out.includes(" on "+mount+" ");}catch{row.mounted=false;}
  const detail=run("hdiutil",["imageinfo","-plist",image]);if(detail.status===0){row.format=/<key>Format<\/key>\s*<string>([^<]*)<\/string>/u.exec(detail.out)?.[1];}
  const used=typeof row.volumeUsedBytes==="number"?row.volumeUsedBytes as number:undefined;
  row.shardsOf32GiBForUsed=used===undefined?undefined:Math.max(1,Math.ceil(used/CAP));
  row.blocksHeldBeyondUsedBytes=used===undefined?undefined:Math.max(0,info.blocks*512-used);
  row.declaredBeyondCapBytes=Math.max(0,info.size-CAP);
  rows.push(row);
  console.log("H197-CENSUS "+JSON.stringify(row));
 }
 expect(images.length).toBeGreaterThan(0);
});

test.skipIf(process.platform!=="darwin")("scratch images: how much of one gibibyte written and deleted returns to the host for a raw read/write image of 32, 33 and 40 GiB (the format of the cache images), with the sibling-volume kick of the product, and what moving data costs per gibibyte",async()=>{
 sweepScratchImagesV1("h197-udrw-");
 const version=run("sw_vers",["-productVersion"]).out.trim(),rows:Record<string,unknown>[]=[];
 const host=statfsSync(tmpdir());
 expect(host.bavail*host.bsize,"scratch space for a 1 GiB fill and a 256 MiB canary").toBeGreaterThan(8*GIB);
 for(const size of[32,33,40]){
  const dir=mkdtempSync(join(tmpdir(),`h197-udrw-${size}-`)),image=join(dir,"i.dmg"),mount=join(dir,"m"),row:Record<string,unknown>={format:"UDIF raw",declaredGiB:size,macOS:version};
  let container="",kickVolume="";
  const unguard=guardScratchImageV1(dir);
  try{
   mkdirSync(mount);
   const created=run("hdiutil",["create","-size",size+"g","-type","UDIF","-layout","GPTSPUD","-fs","Case-sensitive APFS","-volname","h197","-ov",image]);row.create=created.status;
   if(created.status!==0){row.createError=created.err.slice(-200);rows.push(row);continue;}
   row.createdAllocatedBytes=allocated(image);
   const attached=run("hdiutil",["attach","-nobrowse","-mountpoint",mount,image]);row.attach=attached.status;
   if(attached.status!==0){row.attachError=attached.err.slice(-200);rows.push(row);continue;}
   container=/APFSContainerReference<\/key>\s*<string>([^<]*)</u.exec(run("diskutil",["info","-plist",mount]).out)?.[1]??"";row.container=container;
   const filled=performance.now();
   row.fill=run("dd",["if=/dev/urandom","of="+join(mount,"fill"),"bs=1m","count=1024"]).status;run("sync",[]);
   row.fillMillisecondsPerGiB=Math.round(performance.now()-filled);
   await sleep(3000);row.afterFillBytes=allocated(image);
   rmSync(join(mount,"fill"),{force:true});run("sync",[]);await sleep(8000);row.afterDeleteBytes=allocated(image);
   if(container!==""){
    const added=run("diskutil",["apfs","addVolume",container,"APFS","h197kick"+process.pid]);row.kickAdd=added.status;
    const where=/Volume (disk\d+s\d+)/u.exec(added.out+added.err)?.[1]??"";kickVolume=where;
    const point=run("diskutil",["info","-plist",where]).out.match(/MountPoint<\/key>\s*<string>([^<]*)</u)?.[1];
    if(where!==""&&point){
     row.kickFill=run("dd",["if=/dev/urandom","of="+join(point,"canary"),"bs=1m","count=256"]).status;run("sync",[]);
     rmSync(join(point,"canary"),{force:true});run("sync",[]);
     run("diskutil",["unmount",where]);const gone=run("diskutil",["apfs","deleteVolume",where]);row.kickDelete=gone.status;kickVolume="";
    }
    await sleep(6000);
   }
   row.afterKickBytes=allocated(image);
   const detached=run("hdiutil",["detach",mount]);row.detach=detached.status;if(detached.status!==0)run("hdiutil",["detach","-force",mount]);
   row.afterDetachBytes=allocated(image);
   const compacted=run("hdiutil",["compact",image]);row.compact=compacted.status;row.compactMessage=(compacted.err+compacted.out).trim().slice(-100);
   row.afterCompactBytes=allocated(image);
   const copied=performance.now();run("cp",[image,image+".copy"]);row.copyWholeImageMilliseconds=Math.round(performance.now()-copied);
   row.copyAllocatedBytes=allocated(image+".copy");
  }finally{
   if(kickVolume!=="")run("diskutil",["apfs","deleteVolume",kickVolume]);
   purgeScratchImageV1(dir);unguard();
  }
  rows.push(row);
  const afterFill=row.afterFillBytes as number,returned=afterFill-(row.afterKickBytes as number);
  row.returnedByKickMiB=Math.round(returned/2**20);row.heldAfterDeleteMiB=Math.round(((row.afterDeleteBytes as number)-(row.createdAllocatedBytes as number))/2**20);
  console.log("H197-HDIUTIL "+JSON.stringify(row));
 }
 expect(rows.length).toBe(3);
 expect(rows.every(row=>row.create===0&&row.attach===0&&typeof row.afterKickBytes==="number"),JSON.stringify(rows)).toBe(true);
 expect(rows.every(row=>(row.afterFillBytes as number)>(row.createdAllocatedBytes as number)),"writing a gibibyte grew every backing file").toBe(true);
},2400000);
