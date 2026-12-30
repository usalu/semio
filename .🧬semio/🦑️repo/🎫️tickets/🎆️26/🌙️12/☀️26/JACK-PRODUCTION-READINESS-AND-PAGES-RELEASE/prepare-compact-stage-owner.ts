import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { entries } from "./compact-stage-vitest";
import { landBaseProblemsV1, landChangesetV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),stage=join(generated,"pv1"),pending=stage+"-tmp";
const manifest=JSON.parse(await readFile(join(generated,"pv","manifest.json"),"utf8"));
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
assert.equal(manifest.files.length,4);
await assert.rejects(lstat(stage),{code:"ENOENT"});
await mkdir(pending);
try{
  const bases:Record<string,string|null>={};
  for(const row of manifest.files){
    const live=join(root,row.path),after=entries.get(live);
    assert(after&&sha(Buffer.from(after))===row.post,row.path);
    bases[row.path]=row.pre;
    if(row.pre===null)await assert.rejects(lstat(live),{code:"ENOENT"});
    else{
      assert((await lstat(live)).isFile());
      const base=await readFile(live),target=join(pending,"base",row.pre);
      assert.equal(sha(base),row.pre,row.path);
      assert(target.length<=256,target);
      await mkdir(dirname(target),{recursive:true});
      await writeFile(target,base,{flag:"wx"});
    }
    const target=join(pending,"tree",row.path);
    assert(target.length<=256,target);
    await mkdir(dirname(target),{recursive:true});
    await writeFile(target,after,{flag:"wx"});
  }
  await writeFile(join(pending,"stage.json"),JSON.stringify({version:1,id:"pv1",lane:"agent",title:"Validate content-addressed compact Repo land stages",bases,deletes:[]},null,2)+"\n",{flag:"wx"});
  const changeset=landChangesetV1(pending);
  assert.deepEqual(landBaseProblemsV1(root,changeset),[]);
  assert.deepEqual(changeset.entries.map(row=>[row.path,row.base,row.after]).sort(),manifest.files.map(row=>[row.path,row.pre,row.post]).sort());
  await rename(pending,stage);
  console.log(JSON.stringify({stage:relative(root,stage),entries:changeset.entries.length}));
}catch(error){
  await rm(pending,{recursive:true,force:true});
  throw error;
}
