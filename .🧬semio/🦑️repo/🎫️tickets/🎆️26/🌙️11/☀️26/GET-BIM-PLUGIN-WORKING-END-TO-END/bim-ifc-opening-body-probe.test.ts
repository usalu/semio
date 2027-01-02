import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {ifcOpeningBodyFixtureV1} from "./bim-ifc-opening-body-fixture.ts";
import {verifyIfcOpeningBodyV1} from "./bim-ifc-opening-body-model.ts";
import {ifcOpeningBodyScopeFilesV1} from "./bim-ifc-opening-body-proof.ts";
import {BROWSER_SUITE_FILES_V1,assertBrowserSuiteDependenciesV1} from "./bim-browser-suite.mjs";
import {captureScopedBrowserSuiteV1} from "./bim-scoped-browser-suite.ts";

const good=()=>({openings:{"ifc-0000000000000000000300":{host:"ifc-00000000000000000000Fe",kind:{Void:{width:.2,height:1}},offset:.45,sill_override:.5}},walls:{"ifc-00000000000000000000Fe":{location:"Center",axis:{Line:{start:{x:-.7,y:-.02},end:{x:0,y:-.02}}}}}});
test("physical IFC fixture is captured byte for byte",async()=>{
  expect(ifcOpeningBodyFixtureV1).toBe(await readFile(join(import.meta.dirname,"ifc-offset-void.ifc"),"utf8"));
  expect(Bun.SHA256.hash(ifcOpeningBodyFixtureV1,"hex")).toBe("f14e228ab5f25aa5b26fd24c02f12fc5f3f6aa6c7c84e4b22ee8a654e2d07baf");
});
test("native opening oracle rejects the old shifted center, wrong host and missing void",()=>{
  expect(verifyIfcOpeningBodyV1(good())).toEqual({openings:1,id:"ifc-0000000000000000000300",offset:.45});
  const shifted=good();shifted.openings["ifc-0000000000000000000300"].offset=.35;expect(()=>verifyIfcOpeningBodyV1(shifted)).toThrow("Native opening differs");
  const host=good();host.openings["ifc-0000000000000000000300"].host="wrong";expect(()=>verifyIfcOpeningBodyV1(host)).toThrow("Native opening differs");
  const missing=good();delete (missing.openings as Record<string,unknown>)["ifc-0000000000000000000300"];expect(()=>verifyIfcOpeningBodyV1(missing)).toThrow("Unexpected native opening population");
});
test("scope closure and absent input fail before browser capture",async()=>{
  const scope=[...ifcOpeningBodyScopeFilesV1],known=[...BROWSER_SUITE_FILES_V1,...scope];
  const inputs=await Promise.all(scope.map(path=>readFile(join(import.meta.dirname,path)).then(bytes=>({path,bytes}))));
  expect(()=>assertBrowserSuiteDependenciesV1(inputs,known)).not.toThrow();
  for(const path of scope.filter(path=>!path.endsWith("-browser.ts")))
    expect(()=>assertBrowserSuiteDependenciesV1(inputs,known.filter((value:string)=>value!==path))).toThrow("Unreviewed suite dependency");
  await expect(captureScopedBrowserSuiteV1({folder:join(import.meta.dirname,"🗑️generated"),sourceRoot:process.cwd(),supportRoot:import.meta.dirname,paths:["bim-scope-missing-witness.ts"]})).rejects.toThrow();
});
