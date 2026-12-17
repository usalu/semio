import {test} from "node:test";
import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {mkdtemp, mkdir, readFile, rm, stat, symlink, writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {composeGuardedCut} from "./guarded-cut-compose.ts";
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const bytes=(text:string)=>new TextEncoder().encode(text);
test("physical composition preserves base, writes exact bytes and rejects unsafe edits",async()=>{
 const dir=await mkdtemp(join(tmpdir(),"cut-")),base=join(dir,"base");
 try{
  await mkdir(base); await writeFile(join(base,"old"),"old"); await writeFile(join(base,"gone"),"gone"); await writeFile(join(base,"keep"),"keep");
  const signal=new AbortController().signal, allowed=()=>true;
  const cut=await composeGuardedCut(base,dir,[{path:"old",base:sha("old"),after:bytes("new"),executable:true},{path:"new/file",base:null,after:bytes("added")},{path:"gone",base:sha("gone"),after:null}],allowed,signal);
  assert.equal(await readFile(join(cut,"old"),"utf8"),"new"); assert.equal((await stat(join(cut,"old"))).mode&0o111,0o111);
  assert.equal(await readFile(join(cut,"new/file"),"utf8"),"added"); assert.equal(await readFile(join(cut,"keep"),"utf8"),"keep");
  await assert.rejects(stat(join(cut,"gone"))); assert.equal(await readFile(join(base,"old"),"utf8"),"old"); assert.equal(await readFile(join(base,"gone"),"utf8"),"gone");
  for(const edits of [[{path:"old",base:sha("wrong"),after:bytes("x")}],[{path:"old",base:null,after:bytes("x")}],[{path:"../escape",base:null,after:bytes("x")}],[{path:"x",base:null,after:bytes("x")},{path:"x",base:null,after:bytes("y")}]])await assert.rejects(composeGuardedCut(base,dir,edits,allowed,signal));
  await symlink(dir,join(base,"link")); await assert.rejects(composeGuardedCut(base,dir,[{path:"link/out",base:null,after:bytes("x")}],allowed,signal));
  await assert.rejects(composeGuardedCut(base,dir,[{path:"x",base:null,after:bytes("x")}],()=>false,signal));
 }finally{await rm(dir,{recursive:true,force:true});}
});
