/** 🧹 Shares exact older IFC build asset blocks while preserving their package paths. */
import assert from "node:assert/strict";
import {constants} from "node:fs";
import {chmod,copyFile,lstat,mkdtemp,readdir,realpath,rename,rm,statfs,utimes} from "node:fs/promises";
import {join,resolve} from "node:path";

const root=resolve(import.meta.dirname,"🗑️generated"),age=Date.now()-3_600_000;
const budget=Number(Bun.argv[2]??1024)*1024*1024;
assert.ok(Number.isSafeInteger(budget)&&budget>0&&budget<=12*1024*1024*1024);
assert.equal(await realpath(root),root);
type Entry={path:string;raw:boolean;size:number;ino:number;dev:number;mtimeMs:number;mode:number;atime:Date;mtime:Date};
const batches=new Map<string,Entry[]>();
const isAsset=/^(?:app[.]js|edition-worker[.]js|ifc-chunk-[a-zA-Z0-9]+[.]js)$/u;
for(const folder of await readdir(root,{withFileTypes:true})){
 if(!folder.isDirectory()||!/^[a-z0-9][a-z0-9-]+$/u.test(folder.name))continue;
 const dir=join(root,folder.name),index=await lstat(join(dir,"index.html")).catch(error=>{if(error.code!=="ENOENT")throw error;});
 if(!index?.isFile()||index.mtimeMs>=age||await realpath(dir)!==dir)continue;
 const entries=await readdir(dir,{withFileTypes:true});
 const raw=!entries.some(file=>file.name===".ifc-poc.json");
 for(const file of entries){
  if(!file.isFile()||!isAsset.test(file.name))continue;
  const path=join(dir,file.name);
  if(Buffer.byteLength(path)>256)continue;
  const st=await lstat(path);
  if(!st.isFile()||st.mtimeMs>=age||st.size<131_072||st.size>8*1024*1024)continue;
  const key=file.name+":"+st.size,group=batches.get(key)??[];
  group.push({path,raw,size:st.size,ino:st.ino,dev:st.dev,mtimeMs:st.mtimeMs,mode:st.mode,atime:st.atime,mtime:st.mtime});
  batches.set(key,group);
 }
}
const ordered=[...batches.values()].filter(rows=>rows.length>1&&rows.some(row=>row.raw))
 .sort((a,b)=>b[0]!.size*(b.length-1)-a[0]!.size*(a.length-1));
const digest=async(path:string)=>new Bun.CryptoHasher("sha256").update(await Bun.file(path).bytes()).digest("hex");
async function sameFile(entry:Entry){
 const row=await lstat(entry.path);
 return row.isFile()&&row.dev===entry.dev&&row.ino===entry.ino&&row.size===entry.size&&row.mtimeMs===entry.mtimeMs&&await realpath(entry.path)===entry.path;
}
const before=await statfs(root),scratch=await mkdtemp(join(root,"ifc-raw-apfs-")),stage=join(scratch,"asset");
let bytes=0,files=0,hashed=0;
try{
 for(const batch of ordered){
  const witnesses=new Map<string,Entry>();
  for(const entry of batch.toSorted((a,b)=>Number(a.raw)-Number(b.raw))){
   if(!await sameFile(entry))continue;
   const pin=await digest(entry.path);
   hashed+=entry.size;
   const source=witnesses.get(pin);
   if(!source){witnesses.set(pin,entry);continue;}
   if(!entry.raw||source.dev!==entry.dev||source.ino===entry.ino||!await sameFile(source))continue;
   await copyFile(source.path,stage,constants.COPYFILE_EXCL|constants.COPYFILE_FICLONE_FORCE);
   if(await digest(stage)!==pin||!await sameFile(entry)){
    await rm(stage);
    continue;
   }
   await chmod(stage,entry.mode&0o777);
   await utimes(stage,entry.atime,entry.mtime);
   if(!await sameFile(entry)){await rm(stage);continue;}
   await rename(stage,entry.path);
   assert.equal(await digest(entry.path),pin,entry.path);
   bytes+=entry.size;files++;
   if(bytes>=budget)break;
  }
  if(bytes>=budget)break;
 }
}finally{await rm(scratch,{recursive:true,force:true});}
const after=await statfs(root);
console.log(JSON.stringify({files,bytes,hashed,freeBefore:before.bavail*before.bsize,freeAfter:after.bavail*after.bsize}));
