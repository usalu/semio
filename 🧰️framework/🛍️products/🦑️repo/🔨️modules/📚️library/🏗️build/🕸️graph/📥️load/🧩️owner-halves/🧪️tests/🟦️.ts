/** 🧩️ Contract: an owner asked with a grown input set derives its target half once (the memo holds it under the effects of the inputs), a stale input row re-derives only the input half, and the answer is the facts of the unsplit derivation.
 * @see ../🟦️.ts
 * @see ../../🟦️.ts `observeOwnerFactsMemoizedV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import fixture from "../../../../🧪️tests/🧫️fixtures/🕸️graph/🔣️.json";
import {readBuildOwnerRegistryV1,readBuildGraphSelectionV1,type BuildOwnerAdmissionFactsV1} from "../../../🚪️admission/🟦️.ts";
import * as observation from "../../../../👁️observation/🟨️.mjs";
import {observeOwnerFactsMemoizedV1} from "../../🟦️.ts";
import {askOwnerHalvesV1,ownerQuestionSuffixV1,type OwnerQuestionV1} from "../🟦️.ts";

const producer=await import("../../../📥️inference/🟨️.mjs"),row=fixture.ownerAdmission,registry=readBuildOwnerRegistryV1(row.registry),selection=readBuildGraphSelectionV1(row.selection);
const files={"app/📋️project.json":JSON.stringify({name:"app",targets:{test:{executor:"repo:script",cache:false,inputs:["^api"],dependsOn:["^build"],options:{command:"repo ./📜️script.ts test",cwd:"app"},metadata:{semio:{execution:{version:1,kind:"source"}}}}}}),"app/📜️script.ts":"import {thing} from \"../library/api.ts\";export const current = thing;\n","library/📋️project.json":JSON.stringify({name:"lib",namedInputs:{api:["{projectRoot}/types/**/*"]},targets:{}}),"library/api.ts":"export const thing = {value:1};\n","library/types/data.json":"{\"version\":1}\n","📋️build-owners.json":JSON.stringify(row.registry)};
const roots:string[]=[];
const lab=async()=>{const root=await mkdtemp(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"owner-halves-"));roots.push(root);for(const[path,bytes]of Object.entries(files)){await mkdir(dirname(join(root,path)),{recursive:true});await writeFile(join(root,path),bytes);}return root;};
afterAll(async()=>{for(const root of roots)await rm(root,{recursive:true,force:true});});

const harness=(root:string,scope:string)=>{
 const app=registry.owners.find(each=>each.name==="app")!,derived={inputs:0,targets:0},stale=new Set<string>(),context={workspaceRoot:root,selection,nativeCache:new Map(),nativeClosures:new Map()};
 const ask=(inputs:string[])=>askOwnerHalvesV1<BuildOwnerAdmissionFactsV1>({inputs,empty:producer.EMPTY_OWNER_INPUT_EFFECTS_V1,merge:producer.mergeOwnerAdmissionFactsV1,ask:async(question:OwnerQuestionV1)=>{
  const suffix=ownerQuestionSuffixV1(app.name,["test"],question);
  return await observeOwnerFactsMemoizedV1({key:scope+"\0"+suffix,owner:app.name,hold:async()=>!stale.has(suffix),observation:observation as never,observe:async()=>{derived[question.half]++;return question.half==="inputs"?producer.discoverBuildOwnerAdmissionFactsV1(app,["test"],registry,context,question.inputs,"inputs"):producer.discoverBuildOwnerAdmissionFactsV1(app,["test"],registry,context,[],"targets",question.effects);}}) as BuildOwnerAdmissionFactsV1;
 }});
 return {app,derived,stale,ask,context};
};

test("a grown input set derives the target half once and a stale input row only the input half",async()=>{
 const root=await lab(),world=harness(root,"scope-"+Math.random());
 const first=await world.ask(["default"]);
 expect(world.derived).toEqual({inputs:1,targets:1});
 const grown=await world.ask(["default","nativeSources"]);
 expect(world.derived).toEqual({inputs:2,targets:1});
 const widest=await world.ask(["default","nativeSources","nativeTestSources"]);
 expect(world.derived).toEqual({inputs:3,targets:1});
 expect(JSON.stringify(grown)).toBe(JSON.stringify(first));expect(JSON.stringify(widest)).toBe(JSON.stringify(first));
 await world.ask(["default"]);
 expect(world.derived).toEqual({inputs:3,targets:1});
 world.stale.add(ownerQuestionSuffixV1("app",["test"],{half:"inputs",inputs:["default"]}));
 const again=await world.ask(["default"]);
 expect(world.derived).toEqual({inputs:4,targets:1});
 expect(JSON.stringify(again)).toBe(JSON.stringify(first));
 const whole=await producer.discoverBuildOwnerAdmissionFactsUnsplitV1(world.app,["test"],registry,world.context,["default"]);
 expect(JSON.stringify(again)).toBe(JSON.stringify(whole));
},180000);

test("a stale target row re-derives only the target half",async()=>{
 const root=await lab(),world=harness(root,"scope-"+Math.random());
 await world.ask(["default"]);
 const effects=(await producer.discoverBuildOwnerAdmissionFactsV1(world.app,["test"],registry,world.context,["default"],"inputs")).inputEffects!;
 world.stale.add(ownerQuestionSuffixV1("app",["test"],{half:"targets",effects}));
 await world.ask(["default"]);
 expect(world.derived).toEqual({inputs:1,targets:2});
},180000);

test("the halves of one owner have distinct suffixes that start with the owner",()=>{
 const inputs=ownerQuestionSuffixV1("app",["test"],{half:"inputs",inputs:["default"]}),targets=ownerQuestionSuffixV1("app",["test"],{half:"targets",effects:producer.EMPTY_OWNER_INPUT_EFFECTS_V1});
 expect(inputs).not.toBe(targets);
 for(const suffix of [inputs,targets])expect(suffix.slice(0,suffix.indexOf("\0"))).toBe("app");
});
