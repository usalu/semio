/** 🧹 Retains manifests while removing old disposable eight-file builds from this ticket. */
import assert from "node:assert/strict";
import {lstat,readdir,realpath,rmdir,unlink,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const root=resolve(import.meta.dirname,"🗑️generated"),apply=process.argv.at(-1)==="--apply";
const cutoff=Date.parse("2026-12-29T00:00:00Z");
const roster=[".nojekyll","404.html","CNAME","app.js","edition-worker.js","index.html","loader.js","wall.ifc"];
assert.equal(await realpath(root),root);
const entries=await readdir(root,{withFileTypes:true});
const found=[];
for(const entry of entries){
 if(!entry.isDirectory()||/^r\d+-auth$/u.test(entry.name))continue;
 const dir=join(root,entry.name),stat=await lstat(dir);
 if(stat.mtimeMs>=cutoff)continue;
 const children=await readdir(dir,{withFileTypes:true});
 if(children.some(child=>!child.isFile())||children.map(child=>child.name).sort().join("\0")!==roster.join("\0"))continue;
 const inventory=await inspectStandaloneIfcPages(dir);
 found.push({directory:entry.name,modified:stat.mtime.toISOString(),bytes:inventory.bytes,sha256:inventory.sha256,files:inventory.files});
}
const bytes=found.reduce((total,row)=>total+row.bytes,0);
if(apply){
 const receipt=join(root,"old-standalone-scratch-20261229.json");
 await writeFile(receipt,JSON.stringify({cutoff:new Date(cutoff).toISOString(),builds:found},null,2)+"\n",{flag:"wx"});
 for(const row of found){
  const dir=join(root,row.directory),now=await inspectStandaloneIfcPages(dir);
  assert.equal(now.sha256,row.sha256,dir);
  for(const name of roster)await unlink(join(dir,name));
  await rmdir(dir);
 }
}
console.log(JSON.stringify({directories:found.length,bytes,applied:apply,retained:"manifests and authenticated releases"}));
