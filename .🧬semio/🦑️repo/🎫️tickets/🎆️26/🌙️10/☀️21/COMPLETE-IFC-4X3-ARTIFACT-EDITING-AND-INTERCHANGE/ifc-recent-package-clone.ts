/** 🧹 Shares exact macOS generated package bytes while preserving every release path. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,realpath,readdir,rename,unlink} from "node:fs/promises";
import {join,resolve} from "node:path";

assert.equal(process.platform,"darwin");
const root=resolve(import.meta.dirname,"🗑️generated"),apply=Bun.argv[2]==="--apply";
assert.equal(await realpath(root),root);
const hash=async(file:string)=>createHash("sha256").update(new Uint8Array(await Bun.file(file).arrayBuffer())).digest("hex");
const free=()=>Number(Bun.spawnSync(["df","-k",root]).stdout.toString().trim().split("\n").at(-1)?.trim().split(/\s+/u)[3])*1024;
const previous=free();
let assets=0,logicalBytes=0;
for(const name of (await readdir(root)).filter(name=>/^r40[1-9]-[ab]$/u.test(name)).sort()){
 const raw=join(root,name),auth=join(root,name.replace(/-[ab]$/u,"-auth"));
 if(!await Bun.file(join(auth,".ifc-poc.json")).exists())continue;
 assert.equal(await realpath(raw),raw);
 assert.equal(await realpath(auth),auth);
 for(const file of (await readdir(raw)).sort()){
  if(!/^(?:app|edition-worker|ifc-chunk-[a-z0-9]+)[.]js$/u.test(file))continue;
  const target=join(raw,file),source=join(auth,file);
  if(!await Bun.file(source).exists())continue;
  const [a,b]=await Promise.all([lstat(target),lstat(source)]);
  if(!a.isFile()||!b.isFile()||a.size<32768||a.size!==b.size||a.mode!==b.mode||a.ino===b.ino)continue;
  const digest=await hash(target);
  if(await hash(source)!==digest)continue;
  if(apply){
   const temp=target+".clone-"+process.pid;
   assert.ok(temp.length<=256);
   assert.equal(await Bun.file(temp).exists(),false,temp);
   try{
    const copy=Bun.spawnSync(["/bin/cp","-c","-p",source,temp]);
    assert.equal(copy.exitCode,0,copy.stderr.toString());
    const stamp=Bun.spawnSync(["/usr/bin/touch","-r",target,temp]);
    assert.equal(stamp.exitCode,0,stamp.stderr.toString());
    const [cloned,live]=await Promise.all([lstat(temp),lstat(target)]);
    assert.equal(cloned.mode,a.mode);
    assert.equal(cloned.mtimeMs,a.mtimeMs);
    assert.equal(live.ino,a.ino);
    assert.equal(await hash(temp),digest);
    assert.equal(await hash(target),digest);
    await rename(temp,target);
   }finally{
    await unlink(temp).catch(error=>{if(error.code!=="ENOENT")throw error;});
   }
  }
  assets++;
  logicalBytes+=a.size;
 }
}
console.log(JSON.stringify({applied:apply,assets,logicalBytes,freeBefore:previous,freeAfter:free()}));
