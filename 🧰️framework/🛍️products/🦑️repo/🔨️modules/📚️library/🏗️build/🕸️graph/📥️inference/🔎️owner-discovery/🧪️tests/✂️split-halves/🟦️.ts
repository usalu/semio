/** ✂️ Contract: the target half and the input half of an owner join to exactly the facts of the unsplit derivation, requests whose input sets differ only by named inputs the project defines itself share one target half, and the input half names the files its patterns match.
 * @see ../../🟨️.mjs `discoverBuildOwnerAdmissionFactsV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🕸️graph/🔣️.json";
import {readBuildOwnerRegistryV1,readBuildGraphSelectionV1,type BuildOwnerAdmissionFactsV1} from "../../../../🚪️admission/🟦️.ts";
import admissionSchema from "../../../../../🧬️schema/🚪️admission.json";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const producer=await import("../../../🟨️.mjs"),row=fixture.ownerAdmission,registry=readBuildOwnerRegistryV1(row.registry),selection=readBuildGraphSelectionV1(row.selection);
const files={"app/📋️project.json":JSON.stringify({name:"app",targets:{test:{executor:"repo:script",cache:false,inputs:["^api"],dependsOn:["^build"],options:{command:"repo ./📜️script.ts test",cwd:"app"},metadata:{semio:{execution:{version:1,kind:"source"}}}}}}),"app/📜️script.ts":"import {thing} from \"../library/api.ts\";export const current = thing;\n","app/data/rows.json":"{}\n","library/📋️project.json":JSON.stringify({name:"lib",namedInputs:{api:["{projectRoot}/types/**/*"]},targets:{}}),"library/api.ts":"export const thing = {value:1};\n","library/types/data.json":"{\"version\":1}\n","📋️build-owners.json":JSON.stringify(row.registry)};
const roots:string[]=[];
const lab=async()=>{const root=await mkdtemp(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"owner-halves-"));roots.push(root);for(const[path,bytes]of Object.entries(files)){await mkdir(dirname(join(root,path)),{recursive:true});await writeFile(join(root,path),bytes);}return root;};
afterAll(async()=>{for(const root of roots)await rm(root,{recursive:true,force:true});});
const context=(workspaceRoot:string)=>({workspaceRoot,selection,nativeCache:new Map(),nativeClosures:new Map()}),owned=(name:string)=>registry.owners.find(each=>each.name===name)!;
const json=(value:unknown)=>JSON.parse(JSON.stringify(value));

const cases:{owner:string;targets:string[];inputs:string[]}[]=[
 {owner:"app",targets:["test"],inputs:[]},
 {owner:"app",targets:["test"],inputs:["default"]},
 {owner:"app",targets:["test"],inputs:["default","nativeSources"]},
 {owner:"app",targets:["test"],inputs:["default","nativeSources","nativeTestSources"]},
 {owner:"app",targets:["test"],inputs:["^other"]},
 {owner:"app",targets:["test"],inputs:["{projectRoot}/data/*.json"]},
 {owner:"app",targets:[],inputs:["default"]},
 {owner:"lib",targets:[],inputs:["api"]},
 {owner:"lib",targets:[],inputs:["api","default"]},
];

test("the two halves join to the facts of the unsplit derivation",async()=>{
 const root=await lab();
 for(const each of cases){
  const owner=owned(each.owner),whole=await producer.discoverBuildOwnerAdmissionFactsUnsplitV1(owner,each.targets,registry,context(root),each.inputs),split=await producer.discoverBuildOwnerAdmissionFactsV1(owner,each.targets,registry,context(root),each.inputs);
  expect(JSON.stringify(split),JSON.stringify(each)).toBe(JSON.stringify(whole));
  expect(validateJsonSchemaSubset({$defs:admissionSchema.$defs,$ref:"#/$defs/ownerFacts"},split)).toEqual([]);
 }
},180000);

test("input sets that differ only by project-defined named inputs have the same effects and one target half",async()=>{
 const root=await lab(),app=owned("app"),effects=async(inputs:string[])=>(await producer.discoverBuildOwnerAdmissionFactsV1(app,["test"],registry,context(root),inputs,"inputs")).inputEffects as unknown as Record<string,unknown>;
 const first=await effects(["default"]),second=await effects(["default","nativeSources"]),third=await effects(["default","nativeSources","nativeTestSources"]);
 expect(second).toEqual(first);expect(third).toEqual(first);
 expect(first).toEqual({requested:true,names:[],carets:[],projects:[],entries:[]});
 const halves=await Promise.all([first,second,third].map(each=>producer.discoverBuildOwnerAdmissionFactsV1(app,["test"],registry,context(root),[],"targets",each as never)));
 expect(JSON.stringify(halves[1])).toBe(JSON.stringify(halves[0]));
 expect(JSON.stringify(halves[2])).toBe(JSON.stringify(halves[0]));
 expect((await effects(["^other"])).carets).toEqual(["other"]);
},180000);

test("the input half names the files of its patterns and nothing of the target half",async()=>{
 const root=await lab(),input=await producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(root),["{projectRoot}/data/*.json"],"inputs") as BuildOwnerAdmissionFactsV1;
 expect(input.observedFiles).toEqual(["app/data/rows.json"]);
 expect(input.files).toEqual([]);expect(input.dependencies).toEqual([]);expect(input.project.targets).toEqual({});
 const target=await producer.discoverBuildOwnerAdmissionFactsV1(owned("app"),["test"],registry,context(root),[],"targets",input.inputEffects) as BuildOwnerAdmissionFactsV1;
 expect(target.observedFiles?.includes("app/data/rows.json")??false).toBe(false);
 expect(target.inputEffects).toBeUndefined();
},180000);
