import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {join,relative} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),capsule=join(generated,"flow-proof3"),stage=join(generated,"py"),pending=stage+"-tmp";
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex"),inventoryBytes=await readFile(join(capsule,"inventory.json"));
assert.equal(hash(inventoryBytes),"ee7193faec237ad299382965123378c9a36677d51dc89f5906c63545dfc027cb");
const inventory=JSON.parse(inventoryBytes.toString()) as {schema:string;entries:{path:string;base:string|null;after:string;file:string}[]};
assert.equal(inventory.schema,"semio.flow.proof-candidate/v1");assert.equal(inventory.entries.length,9);assert.equal(new Set(inventory.entries.map(row=>row.path)).size,9);
await assert.rejects(lstat(stage),{code:"ENOENT"});await mkdir(pending);
try{
 const bases:Record<string,string|null>={},blobs:Record<string,string>={},known=new Map<string,Uint8Array>();
 for(const row of inventory.entries){
  assert(/^\d+\.txt$/.test(row.file));assert(/^[a-f0-9]{64}$/.test(row.after));
  const after=await readFile(join(capsule,row.file));assert.equal(hash(after),row.after,row.path);bases[row.path]=row.base;blobs[row.path]=row.after;known.set("blob/"+row.after,after);
  const live=join(root,row.path);if(row.base===null)await assert.rejects(lstat(live),{code:"ENOENT"});else{assert((await lstat(live)).isFile());const before=await readFile(live);assert.equal(hash(before),row.base,row.path);known.set("base/"+row.base,before)}
 }
 await mkdir(join(pending,"blob"));await mkdir(join(pending,"base"));
 for(const [name,bytes] of known){const path=join(pending,name);assert(path.length<=256,path);await writeFile(path,bytes,{flag:"wx"});assert.equal(hash(await readFile(path)),name.split("/")[1]);}
 await writeFile(join(pending,"stage.json"),JSON.stringify({version:1,id:"py",lane:"agent",title:"Bind Flow browser acceptance to held published content",bases,deletes:[],blobs},null,2)+"\n",{flag:"wx"});
 for(const row of inventory.entries){const live=join(root,row.path);if(row.base===null)await assert.rejects(lstat(live),{code:"ENOENT"});else assert.equal(hash(await readFile(live)),row.base,row.path)}
 await rename(pending,stage);console.log(JSON.stringify({stage:relative(root,stage),entries:inventory.entries.length,physicalFiles:known.size+1,inventory:hash(inventoryBytes)}));
}catch(error){await rm(pending,{recursive:true,force:true});throw error}
