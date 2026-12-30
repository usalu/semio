import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { coreShortChangesetV1 } from "./core-short-changeset";
import pins from "./core-steady-pins.json";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),stage=join(generated,"pw"),pending=stage+"-tmp";
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const candidate=await coreShortChangesetV1(root,"steady");
const r=new Map(pins.r.map(row=>[row.path,row.sha256]));
assert.deepEqual(candidate.entries.map(({path,base,after})=>({path,base,after})),pins.candidate);
await assert.rejects(lstat(stage),{code:"ENOENT"});
await mkdir(pending);
try{
  const bases:Record<string,string|null>={},blobs:Record<string,string>={};
  const known=new Map<string,Uint8Array>();
  for(const entry of candidate.entries){
    assert(entry.op==="write"&&entry.after);
    bases[entry.path]=entry.base;
    blobs[entry.path]=entry.after;
    const after=candidate.bytes.get(entry.path);
    assert(after&&hash(after)===entry.after);
    known.set("blob/"+entry.after,after);
    if(entry.base!==null){
      const source=r.get(entry.path)===entry.base?join(generated,"r","tree",entry.path):join(root,entry.path);
      assert((await lstat(source)).isFile());
      const base=await readFile(source);
      assert.equal(hash(base),entry.base,entry.path);
      known.set("base/"+entry.base,base);
    }else{
      await assert.rejects(lstat(join(root,entry.path)),{code:"ENOENT"});
    }
  }
  await mkdir(join(pending,"blob"));
  await mkdir(join(pending,"base"));
  for(const [name,bytes] of known){
    const path=join(pending,name);
    assert(path.length<=256,path);
    await writeFile(path,bytes,{flag:"wx"});
    assert.equal(hash(await readFile(path)),name.split("/")[1]);
  }
  await writeFile(join(pending,"stage.json"),JSON.stringify({version:1,id:"pw",lane:"agent",title:"Retire orphaned browser core compiles before same-grant reload",bases,deletes:[],blobs},null,2)+"\n",{flag:"wx"});
  await rename(pending,stage);
  console.log(JSON.stringify({stage:relative(root,stage),entries:candidate.entries.length,physicalFiles:known.size+1}));
}catch(error){
  await rm(pending,{recursive:true,force:true});
  throw error;
}
