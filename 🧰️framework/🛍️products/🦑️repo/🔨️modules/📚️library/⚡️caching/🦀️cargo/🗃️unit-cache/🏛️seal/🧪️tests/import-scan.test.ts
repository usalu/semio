import {expect,test} from "bun:test";
import {mkdtempSync,writeFileSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {sealModulesV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/import-scan.json" with {type:"json"};

test("sealed imports exclude generated text and retain real dependencies and assets",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"seal-import-"));
 try{
  const entry=join(root,"entry.ts"),dependency=join(root,"real.ts"),asset=join(root,"asset.json");
  writeFileSync(entry,fixture.source);writeFileSync(dependency,fixture.dependency);writeFileSync(asset,fixture.asset);writeFileSync(join(root,"lazy.ts"),fixture.lazy);
  const imports=new Bun.Transpiler({loader:"ts"}).scanImports(fixture.source).filter(row=>row.kind==="import-statement").map(row=>row.path);
  expect(imports).toEqual(fixture.staticImports);
  const sealed=sealModulesV1(join(root,"cache"),[entry],{attempts:1});
  expect(readFileSync(join(sealed.directory,"asset.json"),"utf8")).toBe(fixture.asset);
  expect(readFileSync(join(sealed.directory,"real.ts"),"utf8")).toBe(fixture.dependency);
  expect(readFileSync(join(sealed.directory,"lazy.ts"),"utf8")).toBe(fixture.lazy);
  writeFileSync(entry,fixture.missingSource);
  expect(()=>sealModulesV1(join(root,"other"),[entry],{attempts:1})).toThrow("missing-real.ts");
  writeFileSync(entry,fixture.missingReexport);
  expect(()=>sealModulesV1(join(root,"export"),[entry],{attempts:1})).toThrow("missing-export.ts");
  writeFileSync(entry,fixture.invalidSource);
  expect(()=>sealModulesV1(join(root,"invalid"),[entry],{attempts:1})).toThrow(/entry\.ts:1:/u);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("compiler wrapper module loads its declared exports",async()=>{
 const wrapper=await import("../../📜️script.ts");
 expect(typeof wrapper.runUnitCacheMainV1).toBe("function");
});
