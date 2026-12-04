import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {landCloneTreeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import {snapshotCloneTreeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪟️copy/🟦️.ts";

assert.equal(process.platform,"win32");
const generated=join(import.meta.dir,"🗑️generated");await mkdir(generated,{recursive:true});
const root=await mkdtemp(join(generated,"snapshot-copy-")),source=join(root,"source"),expected=new Map();
try{
 await mkdir(source);
 for(let branch=0;branch<24;branch++){
  const name=`branch-${branch}`;await mkdir(join(source,name));
  for(let index=0;index<48;index++){
   const path=join(name,`item-${index}`),bytes=Buffer.alloc(512+((branch+index*3)%40)*128,(branch+index)%256);
   await writeFile(join(source,path),bytes);expected.set(path,createHash("sha256").update(bytes).digest("hex"));
  }
 }
 const results=[];
 for(const [index,mode] of ["baseline","snapshot","snapshot","baseline"].entries()){
  const target=join(root,`target-${index}`),start=performance.now();
  await(mode==="baseline"?landCloneTreeV1:snapshotCloneTreeV1)(source,target);
  const milliseconds=Math.round(performance.now()-start);
  for(const [path,digest] of expected)assert.equal(createHash("sha256").update(await readFile(join(target,path))).digest("hex"),digest);
  results.push({mode,milliseconds});
 }
 console.log(JSON.stringify({files:expected.size,results}));
}finally{await rm(root,{recursive:true,force:true});}
