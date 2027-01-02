import {test,expect} from "bun:test";
import spec from "./bim-ifc-lturn-scope.json";
import runtimeSpec from "./bim-ifc-lturn-spec.ts";
import {verifyIfcLturnModelV1} from "./bim-ifc-lturn-model.ts";

const good=()=>({stairs:{[spec.stairId]:{storey:spec.storeyId,...structuredClone(spec.stair)}},storeys:{[spec.storeyId]:{}},slabs:{}});
test("LTurn native model retains authored identity and every supported parameter",()=>{
 expect(runtimeSpec).toEqual(spec);
 expect(verifyIfcLturnModelV1(good())).toEqual({stairs:1,id:spec.stairId});
 for(const mutate of [
  (m:any)=>delete m.stairs[spec.stairId],
  (m:any)=>m.stairs[spec.stairId].flight.LTurn.turn="Right",
  (m:any)=>m.stairs[spec.stairId].top.Unconnected.height=1200,
  (m:any)=>m.stairs[spec.stairId].tread_thickness=0,
  (m:any)=>m.stairs[spec.stairId].storey="wrong",
  (m:any)=>m.slabs[spec.landingId]={},
  (m:any)=>m.stairs.other=m.stairs[spec.stairId],
 ]) {const model=good();mutate(model);expect(()=>verifyIfcLturnModelV1(model)).toThrow();}
});

test("fixture hashes match independent SHA-256 and absent source refuses",async()=>{
 const {readFile}=await import("node:fs/promises"),{createHash}=await import("node:crypto");
 const {readIfcLturnFixtureV1}=await import("./bim-ifc-lturn-fixtures.ts");
 for(const [fixture,name] of [[runtimeSpec.fixtures[0],"ifc-stepped-quarter-turn.ifc"],[runtimeSpec.fixtures[1],"ifc-stepped-quarter-turn-mm.ifc"]] as const){
  const bytes=await readFile(new URL(name,import.meta.url));
  expect(createHash("sha256").update(bytes).digest("hex")).toBe(fixture.sha256);
  await expect(readIfcLturnFixtureV1(import.meta.dirname,fixture)).rejects.toThrow();
 }
});

test("scope result requires both units in both languages and exact imported identity",async()=>{
 const {checkIfcLturnResultsV1}=await import("./bim-ifc-lturn-proof.ts");
 const rows=["en","de"].flatMap(language=>["m","mm"].map(unit=>({language,unit,stairs:1,id:spec.stairId})));
 expect(checkIfcLturnResultsV1(rows)).toEqual(rows);
 expect(()=>checkIfcLturnResultsV1(rows.slice(1))).toThrow();
 expect(()=>checkIfcLturnResultsV1(rows.map((row,i)=>i===1?{...row,id:"wrong"}:row))).toThrow();
});

test("captured scope includes its complete browser source closure",async()=>{
 const {readFile}=await import("node:fs/promises");
 const {ifcLturnScopeFilesV1}=await import("./bim-ifc-lturn-proof.ts");
 const {assertBrowserSuiteDependenciesV1,BROWSER_SUITE_FILES_V1}=await import("./bim-browser-suite.mjs");
 const files=await Promise.all(ifcLturnScopeFilesV1.map(async path=>({path,bytes:await readFile(new URL(path,import.meta.url))})));
 expect(()=>assertBrowserSuiteDependenciesV1(files,[...BROWSER_SUITE_FILES_V1,...ifcLturnScopeFilesV1])).not.toThrow();
 expect(()=>assertBrowserSuiteDependenciesV1(files,[...BROWSER_SUITE_FILES_V1,...ifcLturnScopeFilesV1.filter(path=>path!=="bim-ifc-lturn-fixtures.ts")])).toThrow();
});

test("missing sealed candidate fails before mounted execution",async()=>{
 const {ifcLturnProofV1}=await import("./bim-ifc-lturn-proof.ts");
 await expect(ifcLturnProofV1("0".repeat(64),"1".repeat(64),new AbortController().signal)).rejects.toThrow("requires an existing sealed candidate build receipt");
});

test("browser scope compiles without launching a browser",async()=>{
 const browser=await import("./bim-ifc-lturn-browser.ts");
 expect(typeof browser.ifcLturnBrowserV1).toBe("function");
});
