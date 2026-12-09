/** 🧭️ Excluded cache directory names stay excluded when a dependency install links them to directories. */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{mkdirSync,symlinkSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{runToolSyncV1}from"../../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🟦️.ts";
import{createScratchDirectoryV1,removeScratchDirectoryV1}from"../../../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🟦️.ts";
import{semioSelectFilesV1}from"../../../🟦️.ts";
import{semioCacheInputDigestsV1}from"../../../📥️cache-inputs/🟦️.ts";
import{semioFilesystemInventoryV1}from"../../🟦️.ts";
import fixture from"./🔣️.json" with{type:"json"};
import schema from"./🧬️schema.json" with{type:"json"};

test("excluded dependency directories are ignored even when symlinked",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const root=createScratchDirectoryV1("inventory-law"),workspace=join(root,"w"),external=join(root,"dependency");
 try{
  mkdirSync(external,{recursive:true});writeFileSync(join(external,"data"),"dependency");
  for(const path of fixture.files){const file=join(workspace,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,path);}
  for(const name of fixture.excluded)symlinkSync(external,join(workspace,"a",name),process.platform==="win32"?"junction":"dir");
  const oracle=runToolSyncV1("python",["-I",join(import.meta.dir,"🐍️.py"),workspace,JSON.stringify(fixture.excluded)],{encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(fixture.files);const inventory=await semioFilesystemInventoryV1(workspace);expect(inventory).toEqual(JSON.parse(oracle.stdout));
  const selected=semioSelectFilesV1(inventory,["a/**/*"],[]),digests=await semioCacheInputDigestsV1(workspace,new AbortController().signal)(selected);expect(selected).toEqual(["a/source.ts"]);expect(digests).toHaveLength(1);
 }finally{removeScratchDirectoryV1(root);}
});
