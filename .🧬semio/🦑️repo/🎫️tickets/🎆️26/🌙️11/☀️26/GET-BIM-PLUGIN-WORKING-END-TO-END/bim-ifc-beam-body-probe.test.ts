import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {ifcBeamBodyFixtureV1} from "./bim-ifc-beam-body-fixture.ts";
import {verifyIfcBeamBodyV1} from "./bim-ifc-beam-body-model.ts";
import {ifcBeamBodyScopeFilesV1} from "./bim-ifc-beam-body-proof.ts";
import {BROWSER_SUITE_FILES_V1,assertBrowserSuiteDependenciesV1} from "./bim-browser-suite.mjs";
import {captureScopedBrowserSuiteV1} from "./bim-scoped-browser-suite.ts";

const good=()=>({beams:{"ifc-0000000000000000000012":{beam_type:"bt",storey:"s",axis:{Line:{start:{x:-3.5,y:1.65},end:{x:-1.1,y:1.65}}},top_offset:-2.9,end_top_offset:null}},beam_types:{bt:{profile:{Rectangle:{width:.25,depth:.6}}}},storeys:{s:{height:3,level:0}}});
test("physical IFC fixture is captured byte for byte",async()=>{
  expect(ifcBeamBodyFixtureV1).toBe(await readFile(join(import.meta.dirname,"ifc-horizontal-beam.ifc"),"utf8"));
  expect(Bun.SHA256.hash(ifcBeamBodyFixtureV1,"hex")).toBe("74ee7326ce28f296c22dcbecdcfd2af70b359e3f88dbcf5f7b34f12d283aaca3");
});
test("native beam oracle rejects the old zero-length axis and wrong profile",()=>{
  expect(verifyIfcBeamBodyV1(good())).toEqual({beams:1,id:"ifc-0000000000000000000012"});
  const zero=good();zero.beams["ifc-0000000000000000000012"].axis.Line.end={x:-3.5,y:1.65};expect(()=>verifyIfcBeamBodyV1(zero)).toThrow("Native beam differs");
  const wrong=good();wrong.beam_types.bt.profile.Rectangle.width=.6;expect(()=>verifyIfcBeamBodyV1(wrong)).toThrow("Native beam differs");
  const missing=good();delete (missing.beams as Record<string,unknown>)["ifc-0000000000000000000012"];expect(()=>verifyIfcBeamBodyV1(missing)).toThrow("Unexpected native beam population");
});
test("scope closure and absent input fail before browser capture",async()=>{
  const scope=[...ifcBeamBodyScopeFilesV1],known=[...BROWSER_SUITE_FILES_V1,...scope];
  const inputs=await Promise.all(scope.map(path=>readFile(join(import.meta.dirname,path)).then(bytes=>({path,bytes}))));
  expect(()=>assertBrowserSuiteDependenciesV1(inputs,known)).not.toThrow();
  for(const path of scope.filter(path=>!path.endsWith("-browser.ts")))
    expect(()=>assertBrowserSuiteDependenciesV1(inputs,known.filter((value:string)=>value!==path))).toThrow("Unreviewed suite dependency");
  await expect(captureScopedBrowserSuiteV1({folder:join(import.meta.dirname,"🗑️generated"),sourceRoot:process.cwd(),supportRoot:import.meta.dirname,paths:["bim-scope-missing-witness.ts"]})).rejects.toThrow();
});
