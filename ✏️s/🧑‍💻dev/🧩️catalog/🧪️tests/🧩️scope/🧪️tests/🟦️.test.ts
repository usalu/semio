import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm,symlink} from "node:fs/promises";
import {join,resolve} from "node:path";
import fixture from "./🔣️.json";
import {sourceDeploymentOwnersV1} from "../🟦️.ts";

test("the census excludes generated outputs and rejects source symlinks",async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated");
 await mkdir(base,{recursive:true});const root=await mkdtemp(join(base,"census-"));const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE excluded(name TEXT PRIMARY KEY); INSERT INTO excluded VALUES ('dist'), ('📤️dist')");
  const excluded=(name:string)=>db.query<{found:number},[string]>("SELECT EXISTS(SELECT 1 FROM excluded WHERE name=?) AS found").get(name)!.found===1;
  expect(excluded(fixture.generatedDirectory)).toBe(fixture.expected.generatedExcluded);expect(excluded(fixture.sourceDirectory)).toBe(fixture.expected.sourceExcluded);
  for(const name of ["🧰️framework","🌎️hub","✏️s"])await mkdir(join(root,name));
  const target=join(root,"link-target");await mkdir(target);const linkType=process.platform==="win32"?"junction":"dir";
  const generated=join(root,"✏️s",fixture.generatedDirectory);await mkdir(generated);await symlink(target,join(generated,fixture.linkName),linkType);
  const control={signal:new AbortController().signal,progress:()=>{}};
  expect(await sourceDeploymentOwnersV1(control,root)).toEqual([]);
  const source=join(root,"✏️s",fixture.sourceDirectory);await mkdir(source);await symlink(target,join(source,fixture.linkName),linkType);
  await expect(sourceDeploymentOwnersV1(control,root)).rejects.toThrow();
 }finally{db.close();await rm(root,{recursive:true,force:true});}
});
