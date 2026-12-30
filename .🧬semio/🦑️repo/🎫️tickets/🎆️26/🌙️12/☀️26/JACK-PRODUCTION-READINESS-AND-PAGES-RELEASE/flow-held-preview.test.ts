import {expect,test} from "bun:test";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import fixture from "./flow-held-preview-fixture.json";

test("held preview keeps bounded browser and declaration reads",async()=>{
 const owner=await import(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🟦️.ts"));
 const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","preview-"));try{
  await mkdir(join(root,"🌐️browser"));const browser="🌐️browser/🟨️.js",declaration="🌐️browser/🟦️.d.ts";
  await writeFile(join(root,browser),fixture.browser);await writeFile(join(root,declaration),fixture.declaration);
  const artifact={path:root,files:[browser,declaration],control:{signal:new AbortController().signal}};
  const result=await owner.previewFlowBrowserHeldV1(artifact),db=new Database(":memory:");try{const oracle=db.query("select length(cast(? as blob)) as browser, length(cast(? as blob)) as declaration").get(fixture.browser,fixture.declaration) as {browser:number;declaration:number};expect(result.browserBytes).toBe(oracle.browser);expect(result.declarationBytes).toBe(oracle.declaration);expect(oracle.browser).toBe(fixture.browserBytes);expect(oracle.declaration).toBe(fixture.declarationBytes)}finally{db.close()}expect(result.files).toEqual(artifact.files);
  await rm(join(root,declaration));await expect(owner.previewFlowBrowserHeldV1(artifact)).rejects.toThrow();
  const controller=new AbortController();controller.abort();await expect(owner.previewFlowBrowserHeldV1({...artifact,control:{signal:controller.signal}})).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true})}
});
