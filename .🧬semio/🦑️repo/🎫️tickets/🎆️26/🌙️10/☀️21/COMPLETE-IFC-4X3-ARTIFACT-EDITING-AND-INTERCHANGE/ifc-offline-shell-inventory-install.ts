/** 🧰 Updates the ticket release verifier after the pinned R323 suite has finished. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {join} from "node:path";
const dir=import.meta.dirname;
const file=join(dir,"ifc-standalone-split-inventory.ts");
const current=await Bun.file(file).text();
const digest=(s:string)=>createHash("sha256").update(s).digest("hex");
assert.equal(digest(current),"27854c269ab0df14d12b376c44a7108d64104aa093a7af7387f6b9c5599b6f90");
const replace=(s:string,anchor:string,body:string)=>{
  assert.equal(s.split(anchor).length,2,anchor);
  return s.replace(anchor,body);
};
let next=replace(current,'import {join,resolve} from "node:path";','import {join,resolve} from "node:path";\nimport {verifyIfcOfflineShell} from "./ifc-offline-shell-manifest.ts";');
const oldBase='  assert.deepEqual(names.filter(name=>!chunk.test(name)),base);';
assert.equal(next.split(oldBase).length,3);
next=next.replaceAll(oldBase,'  assert.deepEqual(names.filter(name=>!chunk.test(name)),names.includes("offline.js")?[...base,"offline.js"].sort():base);');
next=replace(next,'  if(!chunks.length)return;','  if(!chunks.length){\n    verifyIfcOfflineShell(sources,"");\n    return;\n  }');
const html='  assert.equal(html.split(\'data-ifc-worker-version="\'+version+\'"\').length,2,"Incorrect HTML worker version for split chunks");';
next=replace(next,html,html+'\n  verifyIfcOfflineShell(sources,version);');
next=replace(next,'  const extra=names.filter(name=>!base.includes(name));\n','');
next=replace(next,'  const chunks=new Set(extra);\n','');
next=replace(next,'    if(path.endsWith(".js"))sources.set(path,contents);','    sources.set(path,contents);');
next=replace(next,'  verifyChunkClosure(sources,chunks);','  verifyStandaloneIfcAssets(sources);');
export const inventorySource=next;
if(import.meta.main){
  console.log(JSON.stringify({scoped:"ifc-standalone-release-inventory",before:digest(current),after:digest(next),applied:process.argv.includes("--apply")}));
  if(process.argv.includes("--apply"))await Bun.write(file,next);
}
