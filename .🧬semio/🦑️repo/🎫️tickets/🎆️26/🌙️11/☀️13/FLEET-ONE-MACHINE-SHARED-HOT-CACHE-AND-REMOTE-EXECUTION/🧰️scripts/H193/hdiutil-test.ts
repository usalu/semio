import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const GIB=2**30;
const run=(program:string,args:string[],timeoutMs=600000)=>{const result=Bun.spawnSync([program,...args],{stdout:"pipe",stderr:"pipe",timeout:timeoutMs});return{status:result.exitCode,out:String(result.stdout).trim().slice(-300),err:String(result.stderr).trim().slice(-300)};};
const allocated=(path:string):number=>{try{const info=statSync(path);if(!info.isDirectory())return info.blocks*512;return readdirSync(path,{recursive:true,withFileTypes:true}).reduce((sum,entry)=>{if(!entry.isFile())return sum;try{return sum+statSync(join(entry.parentPath,entry.name)).blocks*512;}catch{return sum;}},0);}catch{return -1;}};
const sleep=(ms:number)=>new Promise<void>(done=>setTimeout(done,ms));

test.skipIf(process.platform!=="darwin")("a sparse image of 30 GiB and one of 40 GiB: how many blocks the backing file holds after a fill, a delete, a detach and a compact (measured, one gibibyte filled)",async()=>{
 const version=run("sw_vers",["-productVersion"]).out,rows:Record<string,unknown>[]=[];
 for(const[type,suffix]of[["SPARSE",".sparseimage"],["SPARSEBUNDLE",".sparsebundle"]]as const)for(const size of[30,40]){
  const dir=mkdtempSync(join(tmpdir(),`h193-${type.toLowerCase()}-${size}-`)),image=join(dir,"i"+suffix),mount=join(dir,"m"),row:Record<string,unknown>={type,declaredGiB:size,macOS:version};
  try{
   mkdirSync(mount);
   const created=run("hdiutil",["create","-size",size+"g","-type",type,"-fs","Case-sensitive APFS","-volname","h193","-ov",image]);row.create=created.status;
   if(created.status!==0){row.createError=created.err;rows.push(row);continue;}
   row.createdBytes=allocated(image);
   const attached=run("hdiutil",["attach","-nobrowse","-mountpoint",mount,image]);row.attach=attached.status;
   if(attached.status===0){
    const filled=run("dd",["if=/dev/urandom","of="+join(mount,"fill"),"bs=1m","count=1024"]);row.fill=filled.status;run("sync",[]);await sleep(3000);
    row.afterFillBytes=allocated(image);
    rmSync(join(mount,"fill"),{force:true});run("sync",[]);await sleep(8000);
    row.afterDeleteMountedBytes=allocated(image);
    const compactMounted=run("hdiutil",["compact",image]);row.compactMounted=compactMounted.status;row.compactMountedError=compactMounted.err.slice(-120);
    const detached=run("hdiutil",["detach",mount]);row.detach=detached.status;
    if(detached.status!==0){const forced=run("hdiutil",["detach","-force",mount]);row.detachForced=forced.status;}
    row.afterDetachBytes=allocated(image);
    const compacted=run("hdiutil",["compact",image]);row.compactDetached=compacted.status;row.compactDetachedError=compacted.err.slice(-120);
    row.afterCompactBytes=allocated(image);
   }
  }finally{run("hdiutil",["detach","-force",mount]);rmSync(dir,{recursive:true,force:true});}
  rows.push(row);
  console.log("H193-HDIUTIL "+JSON.stringify(row));
 }
 expect(rows.length).toBe(4);
 expect(rows.every(row=>row.create===0&&row.attach===0&&typeof row.afterCompactBytes==="number"),JSON.stringify(rows)).toBe(true);
 expect(rows.every(row=>(row.afterFillBytes as number)>(row.createdBytes as number)),"writing a gibibyte grew every backing file").toBe(true);
},900000);
