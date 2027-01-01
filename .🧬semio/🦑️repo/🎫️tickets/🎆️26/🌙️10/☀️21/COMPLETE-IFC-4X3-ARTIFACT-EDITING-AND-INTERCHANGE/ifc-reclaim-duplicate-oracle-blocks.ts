/** 🧹 Reclaims duplicate blocks while retaining both ticket-local IFC oracle installs. */
import assert from "node:assert/strict";
import {constants} from "node:fs";
import {chmod,copyFile,lstat,mkdtemp,readdir,realpath,rename,rm,statfs,utimes} from "node:fs/promises";
import {join,resolve} from "node:path";
const root=resolve(import.meta.dirname,"🗑️generated"),target=join(root,"ifc312-restored"),source=join(root,"ifc-python312-oracle");
for(const path of [root,source,target])assert.equal(await realpath(path),path);
const digest=async(path:string)=>new Bun.CryptoHasher("sha256").update(await Bun.file(path).bytes()).digest("hex");
const start=await statfs(root),scratch=await mkdtemp(join(root,"ifc-oracle-clone-")),stage=join(scratch,"copy");
let files=0,bytes=0;
async function walk(dir:string){
 for(const entry of await readdir(dir,{withFileTypes:true})){
  const path=join(dir,entry.name);
  if(entry.isDirectory()){await walk(path);continue;}
  if(!entry.isFile()||Buffer.byteLength(path)>256)continue;
  const before=await lstat(path);
  if(!before.isFile()||before.size<131072||Date.now()-before.mtimeMs<3_600_000)continue;
  const canonical=join(source,path.slice(target.length+1));
  const other=await lstat(canonical).catch(error=>{if(error.code!=="ENOENT")throw error;});
  if(!other?.isFile()||before.dev!==other.dev||before.ino===other.ino||before.size!==other.size)continue;
  if(await realpath(path)!==path||await realpath(canonical)!==canonical)continue;
  const pin=await digest(path);
  if(await digest(canonical)!==pin)continue;
  await copyFile(canonical,stage,constants.COPYFILE_EXCL|constants.COPYFILE_FICLONE_FORCE);
  assert.equal(await digest(stage),pin,path);
  await chmod(stage,before.mode&0o777);
  await utimes(stage,before.atime,before.mtime);
  const last=await lstat(path);
  assert.deepEqual([last.dev,last.ino,last.size,last.mtimeMs],[before.dev,before.ino,before.size,before.mtimeMs],path);
  await rename(stage,path);
  assert.equal(await digest(path),pin,path);
  files++;bytes+=before.size;
 }
}
try{await walk(target);}finally{await rm(scratch,{recursive:true,force:true});}
const end=await statfs(root);
console.log(JSON.stringify({files,bytes,freeBefore:start.bavail*start.bsize,freeAfter:end.bavail*end.bsize}));
