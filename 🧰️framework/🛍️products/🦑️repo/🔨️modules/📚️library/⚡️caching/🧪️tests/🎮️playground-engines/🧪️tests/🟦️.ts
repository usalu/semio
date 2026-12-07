import {expect,test} from "bun:test";
import Ajv from "ajv";
import {execFileSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,posix,resolve,win32} from "node:path";
import {createRequire} from "node:module";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {frameworkOsEngineBindingsV1} from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import {engineWasmProducerScriptV1} from "../../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
const require=createRequire(import.meta.url),workspace=resolve(import.meta.dir,"../../../../../../../../..");
const artifactRoot=()=>resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());
const tracked=(glob:string)=>execFileSync("git",["ls-files","-z","--",glob],{cwd:workspace,maxBuffer:1<<28}).toString().split("\0").filter(path=>path&&!path.includes(".🧬semio"));
const authored=()=>{const targets=new Map<string,{dependsOn?:string[]}>();for(const path of tracked("*📋️project.json")){const project=JSON.parse(readFileSync(join(workspace,path),"utf8"));for(const [name,target] of Object.entries<{dependsOn?:string[]}>(project.targets??{}))targets.set(project.name+":"+name,target);}return targets;};
const reach=(start:string,edges:ReadonlyMap<string,readonly string[]>,home:string)=>{const seen=new Set<string>(),queue=[start];while(queue.length){const id=queue.shift()!;if(seen.has(id))continue;seen.add(id);for(const next of edges.get(id)??[])queue.push(next.includes(":")?next:home+":"+next);}return seen;};

test("the engine fixture matches its schema",()=>{expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);});

test("the dev target of a playground row reaches the catalog, support, fonts, native transpile and every declared engine producer",async()=>{
 const root=mkdtempSync(join(artifactRoot(),"pe-"));
 try{
  const location=new URL("../🟦️.ts",import.meta.url).href,{prepareEngineFixtureTargetsV1}:typeof import("../🟦️.ts")=await import(location);
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"cache-playground-engines",maximumElapsedMilliseconds:20000},{workspaceRoot:root},Date.now()),async invocation=>{
   const {preparation,session,component}=await prepareEngineFixtureTargetsV1(process.cwd(),root,invocation,createIssuedResourceControlV1(invocation,"cache:received-preparation",20000));
   const edges=new Map<string,readonly string[]>(),real=authored();
   for(const [id,target] of real)edges.set(id,target.dependsOn??[]);
   for(const [name,target] of Object.entries(preparation))edges.set("@semio-tech/framework-os-dev:"+name,target.dependsOn??[]);
   for(const [name,target] of Object.entries(session))edges.set("@semio-tech/plugin-registry:"+name,target.dependsOn??[]);
   for(const [name,target] of Object.entries(component))edges.set("sample:"+name,target.dependsOn??[]);
   const reached=reach(fixture.dev,edges,"@semio-tech/framework-os-dev");
   expect(fixture.reaches.filter(id=>!reached.has(id))).toEqual([]);
   for(const id of fixture.reaches.filter(id=>!id.startsWith("engine-")&&!id.startsWith("sample:")&&!id.startsWith("fixture-")&&!id.includes("session-fixture")))expect(real.has(id),id).toBe(true);
  });
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test("the real cad playground row declares both browser engines and reaches their wasm producers",()=>{
 const path="🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml",text=readFileSync(join(workspace,path),"utf8");
 const own=(Bun.TOML.parse(text) as any).package.metadata.semio.playground,oracle=require("@iarna/toml").parse(text).package.metadata.semio.playground;
 expect(own).toEqual(oracle);
 const row=own.find((row:{variant:string})=>row.variant==="cad");
 expect(row.engines).toEqual(["./✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust","./✏️s/🧑‍💻dev/📐️cad/📦️packages/🦀️rust"]);
 const real=authored(),names=new Map<string,string>();
 for(const path of tracked("*📋️project.json")){const project=JSON.parse(readFileSync(join(workspace,path),"utf8"));names.set(path.slice(0,-"/📋️project.json".length),project.name);}
 const preparation=[...(row.engines as string[])].map(engine=>names.get(engine.slice(2))+":wasm");
 expect(preparation).toEqual(["@semio-tech/s-spatial-kernel-semio-session-rs:wasm","@semio-tech/s-cad-composition-rs:wasm"]);
 for(const id of preparation)expect(real.has(id),id).toBe(true);
 const engines = row.engines as string[];
 const bindings = engines.map(engine => frameworkOsEngineBindingsV1(engine.slice(2))!);
 expect(bindings.map(binding => binding.files[0])).toEqual(["semio_session.js","cad_geometry.js"]);
 for (const [paths, root] of [[posix, "/semio"], [win32, "C:\\semio"]] as const) {
   const nativeOwners = engines.map(engine => paths.relative(root, paths.resolve(root, engine)));
   expect(nativeOwners.map(owner => frameworkOsEngineBindingsV1(owner))).toEqual(bindings);
   for (const owner of nativeOwners) {
     const {sourceOwner} = frameworkOsEngineBindingsV1(owner)!;
     const project = JSON.parse(readFileSync(join(workspace, sourceOwner, "📋️project.json"), "utf8"));
     expect(engineWasmProducerScriptV1(project, sourceOwner)).toBe(posix.join(sourceOwner, "../../🏗️build/📜️script.ts"));
   }
 }
 const hub=JSON.parse(readFileSync(join(workspace,"🌎️hub/📇️catalog/🔣️.json"),"utf8")),published=JSON.parse(readFileSync(join(workspace,"✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json"),"utf8"));
 expect([...published.contributions,hub].some((owner:{packageRoots:string[]})=>owner.packageRoots.some(root=>path.startsWith(root+"/")))).toBe(true);
 expect(real.has("@semio-tech/s-dev-composition:generate")).toBe(true);
});
