/** 🛂 Exercises stale catalog inputs at the browser build's original guard. */
import { expect, test } from "bun:test";
import { mkdtemp, rm, stat, utimes, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./ifc-catalog-build-guard.json";

const generated=resolve(import.meta.dirname,"🗑️generated");
const owner=pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🗂️catalog/🔒️guard/🟦️.ts")).href;
for(const vector of vectors)test(vector.name,async()=>{
  const {captureCatalogGuardV1,withObservedBrowserSessionV1}=await import(owner);
  const root=await mkdtemp(join(generated,"catalog-guard-"));
  const file=join(root,"source.ts");
  try{
    await writeFile(file,"export const a=1;\n");
    if(vector.rewrite){
      const guard=captureCatalogGuardV1([file]);
      expect(()=>guard()).not.toThrow();
      const before=await stat(file);
      await writeFile(file,"export const a=2;\n");
      await utimes(file,before.atime,before.mtime);
      expect(()=>guard()).toThrow();
    }else{
      let called=false;
      const run=withObservedBrowserSessionV1([file],async()=>{},async()=>false,async()=>{called=true;});
      await expect(run).rejects.toThrow();
      expect(called).toBe(false);
    }
  }finally{await rm(root,{recursive:true,force:true});}
});

test("the observed browser catalog keeps the released output receipt through publication",async()=>{
  const workspace=process.cwd();
  const catalog=await mkdtemp(join(generated,"catalog-receipt-"));
  const path=(relative:string)=>pathToFileURL(resolve(workspace,relative)).href;
  const registry="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
  try{
    const [{withObservedBrowserCatalogV1},{writeCatalogReceiptV1},{GENERATED_CATALOG_PROJECTION,GENERATED_PLAYGROUNDS_PROJECTION,GENERATED_PLUGINS_PROJECTION}]=await Promise.all([
      import(owner),import(path(registry+"/🧾️catalog-receipt/🟦️.ts")),import(path(registry+"/📖️catalog-view/🟦️.ts")),
    ]);
    const files=[GENERATED_CATALOG_PROJECTION,GENERATED_PLAYGROUNDS_PROJECTION,GENERATED_PLUGINS_PROJECTION,"📣️publication.json","🦀️catalog.json"];
    for(const file of files)await writeFile(join(catalog,file),"{}\n");
    writeCatalogReceiptV1(workspace,catalog,[]);
    const stable=await withObservedBrowserCatalogV1(workspace,catalog,async (recheck:()=>Promise<void>)=>{await recheck();return "held";});
    expect(stable).toBe("held");
    await expect(withObservedBrowserCatalogV1(workspace,catalog,async()=>{
      await writeFile(join(catalog,GENERATED_CATALOG_PROJECTION),"[]\n");
    })).rejects.toThrow();
  }finally{await rm(catalog,{recursive:true,force:true});}
});
