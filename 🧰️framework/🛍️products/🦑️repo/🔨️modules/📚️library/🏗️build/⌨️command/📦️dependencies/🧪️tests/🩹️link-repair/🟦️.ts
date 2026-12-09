/** 🩹️ `repo dependencies ensure` repairs dependency links before it installs, also on a checkout that has no dependency store yet.
 * @see ./🔣️.json the language-agnostic cases
 * @see ../../🟦️.ts the repair under test */
import{existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{expect,test}from"bun:test";
import{repairDependencyLinksV1}from"../../🟦️.ts";
import corpus from"./🔣️.json";

for(const row of corpus.cases)test("link repair case "+row.id,async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-link-repair-")));
 try{
  for(const directory of row.directories)mkdirSync(join(root,directory),{recursive:true});
  const before=readdirSync(root,{recursive:true}).sort();
  expect(await repairDependencyLinksV1(root,()=>{})).toEqual([]);
  expect(readdirSync(root,{recursive:true}).sort()).toEqual(before);
  expect(existsSync(join(root,".cache/b/d"))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
