/** 🧪 Exercises the actual candidate EditionSession and real isolated Bun worker. */
import {afterAll,expect,test} from "bun:test";
import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {dirname,resolve} from "node:path";
import {updates} from "./ifc-standalone-r368-portable";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import lock from "./ifc-webifc-oracle-lock.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),edition=resolve(root,"edition.ts"),fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
plugin({name:"earlier-open-real-worker",setup(build){build.onResolve({filter:/[.](?:ts|json)$/u},({path,resolveDir,importer})=>{const target=resolve(resolveDir??dirname(importer),path);if(updates.has(target))return {path:target}});for(const [path,contents] of updates)build.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:path.endsWith(".json")?"json":"ts",resolveDir:dirname(path)}))}});
const g=globalThis as any,RealWorker=g.Worker,oldDocument=g.document,workers:any[]=[];
const prepared=new RealWorker(new URL("./ifc-r368-thread-entry.ts",import.meta.url),{type:"module"});workers.push(prepared);
try{await new Promise<void>((ready,reject)=>{const timeout=setTimeout(()=>reject(Error("worker bootstrap timeout")),10000);prepared.onmessage=(event:MessageEvent)=>{if(event.data?.kind==="test-thread-ready"){clearTimeout(timeout);prepared.onmessage=null;ready()}};prepared.onerror=(error:ErrorEvent)=>{clearTimeout(timeout);reject(error)}});}catch(error){prepared.terminate();throw error}
class IsolatedWorker {constructor(){return prepared}}
g.Worker=IsolatedWorker;g.document={documentElement:{dataset:{ifcWorkerVersion:"0123456789abcdef"}}};
const {EditionSession}=await import(edition);
afterAll(()=>{for(const worker of workers)worker.terminate();g.Worker=RealWorker;g.document=oldDocument});
test("real worker opens IFC2X3, emits progress and retains ordinary material edit",async()=>{
 const source=await Bun.file(fixture).text(),session=new EditionSession("IFC2X3",new Blob([source])),events:string[]=[];
 try{
  await session.open({signal:AbortSignal.timeout(12000),progress:event=>events.push(event.phase)});expect(events.length).toBeGreaterThan(0);
  await session.editPrivateMaterialAtRevision(session.revision!,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed concrete"},{signal:AbortSignal.timeout(12000)});
  const bytes=new Uint8Array(await (await session.save({signal:AbortSignal.timeout(12000)})).arrayBuffer());expect(new TextDecoder().decode(bytes)).toBe(source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');"));
  const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
  const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();try{const id=api.OpenModel(bytes);try{expect(api.GetModelSchema(id)).toBe("IFC2X3");expect(api.GetLine(id,52).Name.value).toBe("Changed concrete")}finally{api.CloseModel(id)}}finally{api.Dispose()}
 }finally{session.close();for(const worker of workers)worker.terminate()}
},30000);
