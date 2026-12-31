/** 🎯️ Law: a capacity stop of ANOTHER owner that reaches the read of a project never counts that project as inferred: the read ends with the stop by name, or the project stands in the graph as a clean read has it. The stop is raised where the project's inference is observed, as a joined shared step would raise it. */
import{afterAll,expect,mock,test}from"bun:test";
import{mkdirSync,rmSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import fixture from"./🔣️.json";
import fixtureSchema from"./🧬️schema/🔣️.json";
import{privateRepositoryWorkspaceV1}from"../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import{GraphOwnerTooHeavyErrorV1}from"../../../../../🧠️memory/🎯️owner-scope/🟨️.mjs";
import{createIssuedResourceControlV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

process.env.SEMIO_GRAPH_WORKERS="0";
for(const name of["SEMIO_GRAPH_FLEET_READ","SEMIO_GRAPH_TAKE","SEMIO_FLEET_STORE_ROOT","SEMIO_REMOTE_CACHE_ENDPOINT"])delete process.env[name];
const repository=await privateRepositoryWorkspaceV1("graph");
declareLibraryBuildTestEnvelopeV1({suite:"build-inference",scratch:"checkout"});
const observed=fileURLToPath(new URL("../../../../../👁️observation/🟨️.mjs",import.meta.url)),real={...await import(observed)as Record<string,any>},stop={armed:false,raised:0};
mock.module(observed,()=>({...real,observeProjectInferenceV1:(...held:any[])=>{if(stop.armed&&held[0]?.fleet===fixture.stopped){stop.raised++;return Promise.reject(new GraphOwnerTooHeavyErrorV1({name:fixture.stoppedOwner,takenBytes:fixture.takenMegabytes*1048576,limitBytes:fixture.limitMegabytes*1048576}));}return real.observeProjectInferenceV1!(...held);}}));
const{default:plugin,libraryBootstrap}=await import("../../../🟨️.mjs") as any;
await libraryBootstrap;
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the fixture is closed under its schema",()=>{expect(new Ajv({strict:true}).validate(fixtureSchema,fixture)).toBe(true);});
test("a stop of another owner that reaches a project ends the read by name or leaves the project inferred, never its bare declaration",async()=>{
 const root=repository.root,inferred=(project:any)=>Object.keys(project?.namedInputs??{}).length;scratch.push(root);
 for(const[path,text]of Object.entries(fixture.files as Record<string,string>)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
 await Bun.sleep(real.OBSERVATION_LIMITS_V1.racyMilliseconds+500);
 stop.armed=true;
 const outcome=await repository.invoke(async original=>{
  const nodes=await plugin.createNodesV2[1](["a","b"].map(name=>name+"/📋️project.json"),{},{workspaceRoot:root,invocation:original,phaseControl:createIssuedResourceControlV1(original,"graph:foreign-owner-stop",0)});
  return Object.assign({},...nodes.map((row:any)=>row[1].projects??{})) as Record<string,any>;
 },{maximumElapsedMilliseconds:600000}).then(projects=>({projects,failure:undefined as unknown}),(failure:unknown)=>({projects:undefined,failure}));
 expect(stop.raised).toBeGreaterThan(0);
 if(outcome.projects===undefined)expect(String((outcome.failure as Error)?.message??outcome.failure)).toContain("too heavy for this machine: "+fixture.stoppedOwner+" ");
 else expect({other:inferred(outcome.projects[fixture.stoppedOwner])>0,stopped:inferred(outcome.projects[fixture.stopped])>0}).toEqual({other:true,stopped:true});
},900000);
