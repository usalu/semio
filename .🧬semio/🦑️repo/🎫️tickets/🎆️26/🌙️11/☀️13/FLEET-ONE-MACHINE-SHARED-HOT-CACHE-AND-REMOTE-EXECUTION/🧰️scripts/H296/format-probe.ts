import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,statSync,statfsSync,writeFileSync} from "node:fs";
import {hostname,tmpdir} from "node:os";
import {join} from "node:path";
import {guardScratchImageV1,purgeScratchImageV1,sweepScratchImagesV1} from "./scratch-image.ts";

const GIB=2**30,MIB=2**20;
const run=(program:string,args:string[],timeoutMs=600000)=>{const r=Bun.spawnSync([program,...args],{stdout:"pipe",stderr:"pipe",timeout:timeoutMs});return{status:r.exitCode,out:String(r.stdout),err:String(r.stderr)};};
const sleep=(ms:number)=>new Promise<void>(done=>setTimeout(done,ms));
const allocated=(path:string):number=>{try{const s=statSync(path);if(!s.isDirectory())return s.blocks*512;let t=0;for(const n of readdirSync(path))t+=allocated(join(path,n));return t;}catch{return -1;}};
const mib=(b:number)=>Math.round(b/MIB);
const free=(dir:string)=>{const s=statfsSync(dir);return s.bavail*s.bsize;};

type Format={name:string;file:string;create:(seed:string,dir:string,image:string,size:number)=>string|undefined;grow:(image:string,size:number)=>{status:number;err:string}};
const seedImage=(dir:string)=>{const seed=join(dir,"seed");mkdirSync(join(seed,".fseventsd"),{recursive:true});writeFileSync(join(seed,".metadata_never_index"),"");writeFileSync(join(seed,".fseventsd","no_log"),"");const raw=join(dir,"seed.dmg");const c=run("hdiutil",["create","-size","64m","-format","UDRW","-nospotlight","-fs","Case-sensitive APFS","-volname","semio","-srcfolder",seed,raw]);return c.status===0?raw:undefined;};
const formats:Format[]=[
 {name:"raw-hdiutil-resize",file:"fixed.dmg",create:(_s,_d,image)=>undefined,grow:(image,size)=>{const r=run("hdiutil",["resize","-size",String(size/MIB)+"m",image]);return{status:r.status,err:r.err};}},
 {name:"asif",file:"fixed.asif",create:(_s,_d,image)=>undefined,grow:(image,size)=>{const r=run("diskutil",["image","resize","--size",String(size),image]);return{status:r.status,err:r.err};}},
 {name:"udsb",file:"fixed.sparsebundle",create:(_s,_d,image)=>undefined,grow:(image,size)=>{const r=run("diskutil",["image","resize","--size",String(size),image]);return{status:r.status,err:r.err};}},
];

test.skipIf(process.platform!=="darwin")("H296 image formats: create, grow, fill, delete, detach, reattach, compact, shrink, with host allocation measured at each step",async()=>{
 sweepScratchImagesV1("h296-");
 const version=run("sw_vers",["-productVersion"]).out.trim();
 const fillMiB=Number(process.env.H296_FILL_MIB??384),sizes=(process.env.H296_SIZES_GIB??"8,40").split(",").map(Number);
 expect(free(tmpdir()),"scratch space").toBeGreaterThan(4*GIB+fillMiB*MIB*2);
 const rows:Record<string,unknown>[]=[];
 for(const format of formats)for(const sizeGiB of sizes){
  const dir=mkdtempSync(join(tmpdir(),"h296-")),image=join(dir,format.file),mount=join(dir,"m");mkdirSync(mount);
  const unguard=guardScratchImageV1(dir);
  const row:Record<string,unknown>={format:format.name,declaredGiB:sizeGiB,host:hostname(),macOS:version};
  const step=(label:string)=>{row[label]=mib(allocated(image));};
  try{
   const seed=seedImage(dir);if(seed===undefined){row.error="seed";rows.push(row);continue;}
   let made;
   if(format.name==="raw-hdiutil-resize")made=run("cp",[seed,image]);
   else made=run("diskutil",["image","create","from",seed,image,"--format",format.name==="asif"?"ASIF":"UDSB"]);
   row.create=made.status;if(made.status!==0){row.createErr=made.err.slice(-200);rows.push(row);continue;}
   step("allocCreatedMiB");
   const g=format.grow(image,sizeGiB*GIB);row.grow=g.status;if(g.status!==0){row.growErr=g.err.slice(-200);rows.push(row);continue;}
   step("allocGrownMiB");
   const t0=performance.now();
   const a=run("diskutil",["image","attach","--nobrowse","--mountOptions","owners","--mountPoint",mount,image]);row.attach=a.status;row.attachMs=Math.round(performance.now()-t0);
   if(a.status!==0){row.attachErr=a.err.slice(-200);rows.push(row);continue;}
   const v=statfsSync(mount);row.volumeGiB=Math.round(v.blocks*v.bsize/GIB*10)/10;
   const t1=performance.now();
   run("dd",["if=/dev/urandom","of="+join(mount,"fill"),"bs=1m","count="+fillMiB]);run("sync",[]);row.fillMs=Math.round(performance.now()-t1);
   step("allocFilledMiB");row.hostFreeFilledMiB=mib(free(tmpdir()));
   rmSync(join(mount,"fill"),{force:true});run("sync",[]);await sleep(6000);step("allocDeletedAttachedMiB");
   const t2=performance.now();const d=run("hdiutil",["detach",mount]);if(d.status!==0)run("hdiutil",["detach","-force",mount]);row.detachMs=Math.round(performance.now()-t2);
   step("allocDetachedMiB");
   const t3=performance.now();const a2=run("diskutil",["image","attach","--nobrowse","--mountOptions","owners","--mountPoint",mount,image]);await sleep(4000);run("hdiutil",["detach",mount]);row.cycleMs=Math.round(performance.now()-t3);row.cycle=a2.status;
   step("allocCycledMiB");row.hostFreeCycledMiB=mib(free(tmpdir()));
   if(format.name==="udsb"){const c=run("hdiutil",["compact",image]);row.compact=c.status;row.compactMsg=(c.err+c.out).trim().slice(-120);step("allocCompactedMiB");}
   if(format.name!=="raw-hdiutil-resize"){const s=run("diskutil",["image","resize","--size","min",image]);row.shrink=s.status;step("allocShrunkMiB");row.shrunkTo=(run("diskutil",["image","resize",image]).out.match(/Current bytes:\s*(.*)/u)?.[1]??"").trim();}
  }finally{purgeScratchImageV1(dir);unguard();}
  rows.push(row);console.log("H296-FORMAT "+JSON.stringify(row));
 }
 expect(rows.length).toBe(formats.length*sizes.length);
},3000000);
