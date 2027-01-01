/** 🧹 Reclaims duplicate blocks in older authenticated IFC Pages evidence. */
import assert from "node:assert/strict";
import {constants} from "node:fs";
import {chmod,copyFile,lstat,mkdtemp,readdir,readFile,realpath,rename,rm,statfs,utimes} from "node:fs/promises";
import {join,resolve} from "node:path";

const root=resolve(import.meta.dirname,"🗑️generated"),age=Date.now()-3_600_000;
const budget=Number(Bun.argv[2]??128)*1024*1024;
assert.ok(Number.isSafeInteger(budget)&&budget>0&&budget<=1280*1024*1024);
assert.equal(await realpath(root),root);
type Entry={path:string;bytes:number;pin:string};
const groups=new Map<string,Entry[]>();
for(const folder of await readdir(root,{withFileTypes:true})){
 if(!folder.isDirectory()||!/^[a-z0-9][a-z0-9-]+$/u.test(folder.name))continue;
 const dir=join(root,folder.name),receipt=join(dir,".ifc-poc.json");
 const info=await lstat(receipt).catch(error=>{if(error.code!=="ENOENT")throw error;});
 if(!info?.isFile()||info.size>16384||info.mtimeMs>=age)continue;
 const manifest=JSON.parse(await readFile(receipt,"utf8")) as {version:number;build:string;files:{path:string;bytes:number;sha256:string}[]};
 if(manifest.version!==1||manifest.build!=="ifc-proof-of-concept")continue;
 for(const row of manifest.files){
  if(row.bytes<65_536||row.bytes>8*1024*1024||!/^[-.a-zA-Z0-9]+$/u.test(row.path)||!/^[a-f0-9]{64}$/u.test(row.sha256))continue;
  const key=row.sha256,entries=groups.get(key)??[];
  entries.push({path:join(dir,row.path),bytes:row.bytes,pin:key});
  groups.set(key,entries);
 }
}
const duplicateGroups=[...groups.values()].filter(entries=>entries.length>1)
 .sort((a,b)=>(b.length-1)*b[0]!.bytes-(a.length-1)*a[0]!.bytes);
const digest=async(path:string)=>new Bun.CryptoHasher("sha256").update(await Bun.file(path).bytes()).digest("hex");
async function owned(entry:Entry){
 const info=await lstat(entry.path);
 assert.ok(Buffer.byteLength(entry.path)<=256&&info.isFile()&&await realpath(entry.path)===entry.path,entry.path);
 assert.equal(info.size,entry.bytes,entry.path);
 assert.ok(info.mtimeMs<age,entry.path);
 assert.equal(await digest(entry.path),entry.pin,entry.path);
 return info;
}

const start=await statfs(root),directory=await mkdtemp(join(root,"ifc-apfs-clone-"));
let completed=0,logical=0;
try{
 for(const [source,...copies] of duplicateGroups){
  const base=await owned(source!);
  for(const entry of copies){
   if(logical>=budget)break;
   const before=await owned(entry);
   if(base.dev!==before.dev||base.ino===before.ino)continue;
   const stage=join(directory,"asset");
   await copyFile(source!.path,stage,constants.COPYFILE_EXCL|constants.COPYFILE_FICLONE_FORCE);
   assert.equal(await digest(stage),entry.pin,entry.path);
   await chmod(stage,before.mode&0o777);
   await utimes(stage,before.atime,before.mtime);
   const last=await lstat(entry.path);
   assert.deepEqual([last.dev,last.ino,last.size,last.mtimeMs],[before.dev,before.ino,before.size,before.mtimeMs],entry.path);
   await rename(stage,entry.path);
   assert.equal(await digest(entry.path),entry.pin,entry.path);
   logical+=entry.bytes;completed++;
  }
  if(logical>=budget)break;
 }
}finally{await rm(directory,{recursive:true,force:true});}
const end=await statfs(root);
console.log(JSON.stringify({completed,logical,freeBefore:start.bavail*start.bsize,freeAfter:end.bavail*end.bsize}));
