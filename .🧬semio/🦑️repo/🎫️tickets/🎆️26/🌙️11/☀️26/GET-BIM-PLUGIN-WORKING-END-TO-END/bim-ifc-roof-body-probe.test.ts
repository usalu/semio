import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {ifcRoofBodyFixtureV1} from "./bim-ifc-roof-body-fixture.ts";
import {verifyIfcRoofBodyV1} from "./bim-ifc-roof-body-model.ts";
import {ifcRoofBodyScopeFilesV1} from "./bim-ifc-roof-body-proof.ts";
import {BROWSER_SUITE_FILES_V1,assertBrowserSuiteDependenciesV1} from "./bim-browser-suite.mjs";
import {captureScopedBrowserSuiteV1} from "./bim-scoped-browser-suite.ts";
const id="ifc-0000000000000000000302";
const good=()=>({roofs:{[id]:{roof_type:"rt",storey:"s",shape:"Flat",base_offset:0,overhang:0,footprint:[[0,0],[2,0],[2,1],[0,1]].map(([x,y])=>({point:{x,y},bulge:0}))}},roof_types:{rt:{layers:[{thickness:.2}]}},storeys:{s:{height:3,level:0}}});
test("physical IFC fixture is captured byte for byte",async()=>{
  expect(ifcRoofBodyFixtureV1).toBe(await readFile(join(import.meta.dirname,"ifc-flat-roof.ifc"),"utf8"));
  expect(Bun.SHA256.hash(ifcRoofBodyFixtureV1,"hex")).toBe("bbf5a17b9971fc9e193017221ec9567115c1667b2e3b3700e8370dd0bb0d596a");
});
test("roof oracle rejects old elevation and wrong physical geometry",()=>{
  expect(verifyIfcRoofBodyV1(good())).toEqual({roofs:1,id,base:3});
  const old=good();old.roofs[id].base_offset=3;expect(()=>verifyIfcRoofBodyV1(old)).toThrow("Native roof differs");
  const outline=good();outline.roofs[id].footprint[1].point.x=3;expect(()=>verifyIfcRoofBodyV1(outline)).toThrow("Native roof differs");
  const thickness=good();thickness.roof_types.rt.layers[0].thickness=.3;expect(()=>verifyIfcRoofBodyV1(thickness)).toThrow("Native roof differs");
  const missing=good();delete (missing.roofs as Record<string,unknown>)[id];expect(()=>verifyIfcRoofBodyV1(missing)).toThrow("Unexpected native roof population");
});
test("scope closure and absent input fail before browser capture",async()=>{
  const scope=[...ifcRoofBodyScopeFilesV1],known=[...BROWSER_SUITE_FILES_V1,...scope];
  const inputs=await Promise.all(scope.map(path=>readFile(join(import.meta.dirname,path)).then(bytes=>({path,bytes}))));
  expect(()=>assertBrowserSuiteDependenciesV1(inputs,known)).not.toThrow();
  for(const path of scope.filter(path=>!path.endsWith("-browser.ts")))
    expect(()=>assertBrowserSuiteDependenciesV1(inputs,known.filter((value:string)=>value!==path))).toThrow("Unreviewed suite dependency");
  await expect(captureScopedBrowserSuiteV1({folder:join(import.meta.dirname,"🗑️generated"),sourceRoot:process.cwd(),supportRoot:import.meta.dirname,paths:["bim-scope-missing-witness.ts"]})).rejects.toThrow();
});
