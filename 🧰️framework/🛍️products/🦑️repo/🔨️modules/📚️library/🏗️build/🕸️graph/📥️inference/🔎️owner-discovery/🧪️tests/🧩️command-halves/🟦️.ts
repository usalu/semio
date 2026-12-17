/** 🧩️ Contract: the facts of an owner join from its input half, one command half per target and its target half to exactly the facts of the unsplit derivation (the reference oracle of this test, never a runtime path), an owner whose command closure gains a module keeps its target half, the closure row of a command lives in its command half alone, and the join is the one an independent model computes.
 * @see ../../🟨️.mjs `discoverBuildOwnerAdmissionFactsV1`
 * @see ../../../../📥️load/🧩️owner-halves/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import base from "../../../../../🧪️tests/🧫️fixtures/🕸️graph/🔣️.json";
import admissionSchema from "../../../../../🧬️schema/🚪️admission.json";
import {readBuildOwnerRegistryV1,readBuildGraphSelectionV1,type BuildOwnerAdmissionFactsV1} from "../../../../🚪️admission/🟦️.ts";
import * as observation from "../../../../../👁️observation/🟨️.mjs";

const producer=await import("../../../🟨️.mjs"),registry=readBuildOwnerRegistryV1(fixture.registry),selection=readBuildGraphSelectionV1(base.ownerAdmission.selection);
const roots:string[]=[];
const lab=async(files:object)=>{const root=await mkdtemp(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"command-halves-"));roots.push(root);for(const[path,bytes]of Object.entries(files)){await mkdir(dirname(join(root,path)),{recursive:true});await writeFile(join(root,path),bytes);}return root;};
afterAll(async()=>{for(const root of roots)await rm(root,{recursive:true,force:true});});
const context=(workspaceRoot:string)=>({workspaceRoot,selection,nativeCache:new Map(),nativeClosures:new Map()}),owned=(name:string)=>registry.owners.find(each=>each.name===name)!;
const answer=async(run:()=>Promise<unknown>)=>{try{return JSON.stringify(await run());}catch(error){return "refused: "+String((error as Error).message);}};
const ajv=new Ajv({strict:false}),validateFacts=ajv.compile({$defs:admissionSchema.$defs,$ref:"#/$defs/ownerFacts"} as never);

test("the halves of an owner join to the facts of the unsplit derivation in every workspace of the vectors",async()=>{
 for(const workspace of fixture.workspaces){
  const root=await lab(workspace.files);
  for(const each of workspace.cases){
   const label=workspace.name+" "+JSON.stringify(each),owner=owned(each.owner);
   const whole=await answer(()=>producer.discoverBuildOwnerAdmissionFactsUnsplitV1(owner,each.targets,registry,context(root),each.inputs));
   const split=await answer(()=>producer.discoverBuildOwnerAdmissionFactsV1(owner,each.targets,registry,context(root),each.inputs));
   expect(split,label).toBe(whole);
   if(!whole.startsWith("refused"))expect(validateFacts(JSON.parse(whole)),label).toBe(true);
  }
 }
},300000);

test("a script that imports a declaration alone is refused by the whole derivation and by the join, one that the compile inputs read is not",async()=>{
 const refused=fixture.workspaces.find(workspace=>workspace.name==="script imports a declaration alone")!,read=fixture.workspaces.find(workspace=>workspace.name==="script imports a declaration the compile inputs read")!;
 const first=await answer(async()=>producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(await lab(refused.files)),[]));
 expect(first).toContain("Runtime source cannot be a declaration: app/📜️script.ts -> ./shape.d.ts");
 expect(await answer(async()=>producer.discoverBuildOwnerAdmissionFactsUnsplitV1(owned("app"),["test"],registry,context(await lab(refused.files)),[]))).toBe(first);
 expect(await answer(async()=>producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(await lab(read.files)),[]))).not.toContain("refused");
},120000);

test("the command half names the resources of its closure, and the facts of every half satisfy the schema",async()=>{
 const workspace=fixture.workspaces.find(each=>each.name==="script reads a resource and imports a module")!,manifest=JSON.parse(workspace.files["app/📋️project.json"]);
 manifest.targets.test.inputs.push({input:"types",dependencies:true});
 const root=await lab({...workspace.files,"app/📋️project.json":JSON.stringify(manifest)});
 const commands=await producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(root),[],"commands") as BuildOwnerAdmissionFactsV1;
 expect(commands.commandEffects).toEqual({resources:{test:["{workspaceRoot}/app/data/rows.json"]},generated:{test:[]},closures:{},declarations:[]});
 expect(commands.files).toContain("library/api.ts");expect(commands.project.targets).toEqual({});
 const targets=await producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(root),[],"targets",producer.EMPTY_OWNER_INPUT_EFFECTS_V1,producer.commandResourcesOfV1([commands])) as BuildOwnerAdmissionFactsV1;
 expect(targets.files).not.toContain("library/api.ts");expect(targets.crossing).toEqual({carets:["api","types"]});
 expect(producer.mergeOwnerAdmissionFactsV1(targets as never,undefined,[commands] as never).dependencyGroups).toEqual(["api","types"]);
 for(const half of [commands,targets])expect(validateFacts(JSON.parse(JSON.stringify(half)))).toBe(true);
});

for(const name of ["script reads a resource and imports a module","cacheable target whose command reads a resource"])test(name+": a module that joins the closure of a command stales its command half alone: the rows of the target half hold, the rows of the unsplit derivation do not",async()=>{
 const cacheable=name.startsWith("cacheable"),workspace=fixture.workspaces.find(each=>each.name===name)!,files={...workspace.files},root=await lab(files);
 const capture=(run:()=>Promise<unknown>)=>observation.captureObservedSourceInputsV1(run as never,undefined,false) as Promise<{value:BuildOwnerAdmissionFactsV1;observations:readonly {kind:string;path:string;fact:string}[]}>;
 const commands=await capture(()=>producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(root),[],"commands")),resources=producer.commandResourcesOfV1([commands.value]);
 const targets=await capture(()=>producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(root),[],"targets",producer.EMPTY_OWNER_INPUT_EFFECTS_V1,resources));
 const whole=await capture(()=>producer.discoverBuildOwnerAdmissionFactsUnsplitV1(owned("app"),["test"],registry,context(root),[]));
 const body=async()=>{await writeFile(join(root,"library/api.ts"),"export const thing = {value:2};\n");};
 const closureRows=(rows:readonly {kind:string;path:string}[])=>rows.filter(row=>row.kind==="global"&&row.path.startsWith("[\"closure-graph\""));
 expect(closureRows(commands.observations).length).toBeGreaterThan(0);expect(closureRows(targets.observations).length).toBe(cacheable?1:0);expect(closureRows(whole.observations).length).toBeGreaterThan(0);
 const stale=async(half:{observations:readonly unknown[]})=>{await producer.prepareOwnerRowsV1(root,half.observations);const rows:{kind:string}[]=[];const holds=await observation.observationsHold(half.observations as never,undefined,undefined,undefined,undefined,(row:{kind:string})=>rows.push(row),undefined,true);return {holds,stale:rows.length};};
 expect(await stale(commands)).toEqual({holds:true,stale:0});expect(await stale(targets)).toEqual({holds:true,stale:0});
 await body();expect(await stale(commands)).toEqual({holds:true,stale:0});expect(await stale(targets)).toEqual({holds:true,stale:0});expect(await stale(whole)).toEqual({holds:true,stale:0});
 await writeFile(join(root,"library/api.ts"),"import {x} from \"./x.ts\";export const thing = {value:x};\n");await writeFile(join(root,"library/x.ts"),"export const x = 1;\n");
 expect((await stale(commands)).holds).toBe(false);expect((await stale(whole)).holds).toBe(false);expect((await stale(targets)).holds).toBe(!cacheable);
 const after=await capture(()=>producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(root),[],"commands"));
 expect(after.value.files).toContain("library/x.ts");expect(commands.value.files).not.toContain("library/x.ts");
 expect(producer.commandResourcesOfV1([after.value]).resources).toEqual(resources.resources);expect(JSON.stringify(producer.commandResourcesOfV1([after.value]).closures)===JSON.stringify(resources.closures)).toBe(!cacheable);
 const again=await capture(()=>producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(root),[],"targets",producer.EMPTY_OWNER_INPUT_EFFECTS_V1,producer.commandResourcesOfV1([after.value])));
 expect(JSON.stringify(again.value)===JSON.stringify(targets.value)).toBe(!cacheable);
 const split=producer.mergeOwnerAdmissionFactsV1(again.value as never,undefined,[after.value] as never),unsplit=(await capture(()=>producer.discoverBuildOwnerAdmissionFactsUnsplitV1(owned("app"),["test"],registry,context(root),[]))).value;
 expect(JSON.stringify(split)).toBe(JSON.stringify(unsplit));
},120000);

test("the join of the halves is the one an independent model computes",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as (string|BuildOwnerAdmissionFactsV1)[];
 expect(expected.length).toBe(fixture.merges.length);
 fixture.merges.forEach((vector,at)=>{
  const actual=((): string|BuildOwnerAdmissionFactsV1=>{try{return producer.mergeOwnerAdmissionFactsV1(structuredClone(vector.base) as never,vector.input as never??undefined,structuredClone(vector.commands) as never);}catch(error){return "refused";}})();
  expect(actual,vector.name).toEqual(expected[at]!);
 });
 expect(expected.filter(row=>row==="refused").length).toBe(1);
});
