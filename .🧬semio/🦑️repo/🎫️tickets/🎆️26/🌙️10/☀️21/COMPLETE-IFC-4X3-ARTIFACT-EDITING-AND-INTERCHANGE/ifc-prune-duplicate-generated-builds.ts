/** 🧹 Prunes authenticated duplicate old standalone build copies from ticket scratch. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readdir,readFile,rmdir,unlink} from "node:fs/promises";
import {join,resolve} from "node:path";

const root=resolve(import.meta.dirname,"🗑️generated"),apply=process.argv.includes("--apply");
const selected=process.argv.find(value=>value.startsWith("--through="));
const through=selected===undefined?255:Number(selected.slice("--through=".length));
assert.ok(Number.isSafeInteger(through)&&through>=1);
assert.ok((await lstat(root)).isDirectory());
const sha=(body:Buffer)=>createHash("sha256").update(body).digest("hex");
const candidates=(await readdir(root,{withFileTypes:true})).filter(entry=>{
  const match=/^r(\d+)-(?:b|ordinary|ordinary-b)$/u.exec(entry.name);
  return entry.isDirectory()&&match&&Number(match[1])<=through;
});
let paths=0,bytes=0;
for(const entry of candidates){
  const revision=entry.name.slice(0,entry.name.indexOf("-")),copy=join(root,entry.name),keeper=join(root,revision+"-a"),auth=join(root,revision+"-auth");
  const metadata=await lstat(auth).catch(()=>undefined);
  if(!metadata?.isDirectory()||!(await lstat(keeper).catch(()=>undefined))?.isDirectory())continue;
  const manifestPath=join(auth,".ifc-poc.json");
  if(!(await lstat(manifestPath).catch(()=>undefined))?.isFile())continue;
  const manifest=JSON.parse(await readFile(manifestPath,"utf8"));
  if(!Array.isArray(manifest.files)||manifest.files.length<8||manifest.files.length>64||
    !manifest.files.every(row=>typeof row.path==="string"&&/^[a-zA-Z0-9._-]+$/u.test(row.path)&&row.path!=="."&&row.path!==".."&&
      /^[a-f0-9]{64}$/u.test(row.sha256)&&Number.isSafeInteger(row.bytes)&&row.bytes>=0))continue;
  const names=manifest.files.map(row=>row.path).sort();
  if(new Set(names).size!==names.length)continue;
  const children=await readdir(copy,{withFileTypes:true});
  if(!children.every(item=>item.isFile())||children.map(item=>item.name).sort().join("\0")!==names.join("\0"))continue;
  let identical=true,total=0;
  for(const row of manifest.files){
    for(const dir of [copy,keeper,auth]){
      const file=join(dir,row.path),stat=await lstat(file).catch(()=>undefined);
      if(!stat?.isFile()||stat.size!==row.bytes||sha(await readFile(file))!==row.sha256){identical=false;break;}
    }
    if(!identical)break;
    total+=row.bytes;
  }
  if(!identical)continue;
  if(apply){
    for(const name of names)await unlink(join(copy,name));
    await rmdir(copy);
  }
  paths++;
  bytes+=total;
}
console.log(JSON.stringify({duplicateDirectories:paths,bytes,applied:apply,retained:"original a and authenticated copies"}));
