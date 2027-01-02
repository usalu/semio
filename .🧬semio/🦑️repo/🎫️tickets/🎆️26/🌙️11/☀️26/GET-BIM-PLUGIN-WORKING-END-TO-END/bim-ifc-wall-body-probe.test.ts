import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { BROWSER_SUITE_FILES_V1,assertBrowserSuiteDependenciesV1 } from "./bim-browser-suite.mjs";
import { captureScopedBrowserSuiteV1 } from "./bim-scoped-browser-suite.ts";
import { centeredWallFixtureV1,verifyCenteredWallModelV1 } from "./bim-ifc-wall-body-model.ts";
import { ifcWallBodyScopeFilesV1 } from "./bim-ifc-wall-body-proof.ts";

function snapshot(oldFallback=false) {
  const walls:Record<string,unknown>={},fixture=centeredWallFixtureV1();
  for(const p of fixture.products.filter(row=>row.kind==="wall")) {
    const x=p.centre[0],y=p.centre[1],width=p.size[0],shift=oldFallback?width/2:0;
    walls["ifc-"+p.guid]={wall_type:"wall-type",axis:{Line:{start:{x:x-width+shift,y},end:{x:x+shift,y}}},location:"Center",base_offset:0,top:{Unconnected:{height:p.height}}};
  }
  return {walls,wall_types:{"wall-type":{layers:[{thickness:.3}]}},columns:{a:{},b:{},c:{},d:{}}};
}

test("centered fixture is byte-pinned and uses separate original geometry",async()=>{
  const fixture=centeredWallFixtureV1();
  expect(fixture.source).toBe(await readFile(new URL("./ifc-wall-body-centered.ifc",import.meta.url),"utf8"));
  expect(fixture.products.filter(row=>row.kind==="wall")).toHaveLength(66);
});
test("native wall oracle accepts exact geometry and rejects the frozen half-width shift",()=>{
  const correct=verifyCenteredWallModelV1(snapshot());
  expect(correct.walls).toBe(66);expect(new Set(correct.ids).size).toBe(66);
  expect(()=>verifyCenteredWallModelV1(snapshot(true))).toThrow("Native wall differs");
  const broken=snapshot();delete broken.walls[Object.keys(broken.walls)[0]!];expect(()=>verifyCenteredWallModelV1(broken)).toThrow("Unexpected imported IFC population");
});
test("scoped suite includes every additional wall and IFC dependency",()=>{
  expect(ifcWallBodyScopeFilesV1).toContain("bim-ifc-wall-body-browser.ts");
  expect(ifcWallBodyScopeFilesV1).toContain("bim-ifc-wall-body-mounted.ts");
  expect(ifcWallBodyScopeFilesV1).toContain("bim-ifc-wall-body-model.ts");
  expect(ifcWallBodyScopeFilesV1).toContain("bim-section-pagination-ifc.ts");
  expect(ifcWallBodyScopeFilesV1).toContain("bim-mounted-ifc-model.ts");
});

test("scope closure rejects missing dependencies and missing physical inputs before capture",async()=>{
  const scope=[...ifcWallBodyScopeFilesV1],known=[...BROWSER_SUITE_FILES_V1,...scope];
  const inputs=await Promise.all(scope.map(async path=>({path,bytes:await readFile(join(import.meta.dirname,path))})));
  expect(()=>assertBrowserSuiteDependenciesV1(inputs,known)).not.toThrow();
  for(const path of scope.filter(path=>!path.endsWith("-browser.ts")))
    expect(()=>assertBrowserSuiteDependenciesV1(inputs,known.filter((value:string)=>value!==path))).toThrow("Unreviewed suite dependency");
  await expect(captureScopedBrowserSuiteV1({folder:join(import.meta.dirname,"🗑️generated"),sourceRoot:process.cwd(),supportRoot:import.meta.dirname,paths:["bim-scope-missing-witness.ts"]})).rejects.toThrow();
});
