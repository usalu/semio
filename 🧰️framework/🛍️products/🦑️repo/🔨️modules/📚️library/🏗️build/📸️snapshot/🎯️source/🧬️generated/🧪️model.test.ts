import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {dirname} from "node:path";
import cases from "./🧪️cases.json";
import {generatedCargoComponentModelArgumentsV1} from "./🟨️.mjs";
import {componentBuildTargets,wire} from "../../../🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs";

test("component model projection uses the real Note manifest and graph command",()=>{
 const manifest=Bun.TOML.parse(readFileSync(cases.manifest,"utf8"));
 const args=generatedCargoComponentModelArgumentsV1(manifest,cases.manifest)!;
 expect(args).toEqual([cases.driver,"component","--manifest",cases.manifest,"--facet","model"]);
 const db=new Database(":memory:");
 try {
  const command=(db.query("select 'repo ' || json_quote(?1) || ' component --manifest ' || json_quote(?2) || ' --facet model' as command").get(cases.driver,cases.manifest) as {command:string}).command;
  wire({coordinates:{buildPath:(path:string)=>path,LIBRARY_ROOT:"repo",POLICY:{toolchains:{cargo:{files:[],environment:[],commands:[]}}}},nativeManifests:{readToml:()=>manifest},targetPolicy:{executionTargetV1:(_:string,target:unknown)=>target,withCacheDecision:(target:unknown)=>target},scriptInputs:{},bootstrap:{}});
  expect(componentBuildTargets(dirname(cases.manifest),process.cwd())["component-model"].options.command).toBe(command);
 } finally {db.close();}
 expect(generatedCargoComponentModelArgumentsV1({},cases.manifest)).toBeUndefined();
 expect(generatedCargoComponentModelArgumentsV1({package:{metadata:{component:{package:"semio:note"},semio:{"component-kind":"other"}}},lib:{"crate-type":["cdylib"]}},cases.manifest)).toBeUndefined();
 expect(()=>generatedCargoComponentModelArgumentsV1({...manifest,lib:{"crate-type":["rlib"]}},cases.manifest)).toThrow();
 for(const path of cases.invalidPaths) expect(()=>generatedCargoComponentModelArgumentsV1(manifest,path)).toThrow();
});
