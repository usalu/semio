/** 🧪 Exercises the actual EditionSession initial-open fence with a bounded fake worker. */
import {afterAll,expect,test} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {updates as red} from "./ifc-standalone-r367-portable";
import {updates as candidate} from "./ifc-earlier-open-liveness-overlay";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),edition=resolve(root,"edition.ts"),helper=resolve(root,"ifc-worker-liveness.ts");
const files=new Map(process.env.IFC_EARLIER_RED==="1"?red:candidate),source=files.get(helper)!;
if(source.split("startup=120_000,private readonly idle=300_000,private readonly grace=5_000").length!==2)throw Error("unexpected helper");
files.set(helper,source.replace("startup=120_000,private readonly idle=300_000,private readonly grace=5_000","startup=20,private readonly idle=30,private readonly grace=5"));
plugin({name:"earlier-initial-open-virtual",setup(build){build.onResolve({filter:/[.](?:ts|json)$/u},({path,resolveDir,importer})=>{const target=resolve(resolveDir??dirname(importer),path);if(files.has(target))return {path:target}});for(const [path,contents] of files)build.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:path.endsWith(".json")?"json":"ts",resolveDir:dirname(path)}))}});
const g=globalThis as any,oldWorker=g.Worker,oldDocument=g.document;let current:any,mode="silent";
class FakeWorker {
 onmessage:any;onerror:any;onmessageerror:any;terminated=false;captured:any;
 constructor(){current=this}
 terminate(){this.terminated=true}
 postMessage(request:any){
  const handler=this.onmessage;this.captured=handler;
  if(request.kind==="open"&&mode==="progress"){
   for(const at of [10,20,30])setTimeout(()=>handler?.({data:{kind:"progress",phase:"parse",completed:at,total:45}}),at);
   setTimeout(()=>handler?.({data:{kind:"opened",state:{revision:"r1",canUndo:true,canRedo:false},preview:{entities:[],meshes:[],findings:[],limited:false}}}),45);
  }else if(request.kind==="export")setTimeout(()=>handler?.({data:{kind:"exported",file:new Blob(["output"])}}),70);
 }
}
g.Worker=FakeWorker;g.document={documentElement:{dataset:{ifcWorkerVersion:"0123456789abcdef"}}};
const {EditionSession}=await import(edition);
afterAll(()=>{g.Worker=oldWorker;g.document=oldDocument});
test("silent initial open expires, terminates its worker and ignores late opened",async()=>{
 mode="silent";const session=new EditionSession("IFC2X3",new Blob(["source"]));
 try{
  const open=session.open({signal:AbortSignal.timeout(300)});await expect(open).rejects.toThrow("ifc.worker.inactive");expect(current.terminated).toBe(true);
  current.captured?.({data:{kind:"opened",state:{revision:"late",canUndo:false,canRedo:false},preview:{entities:[],meshes:[],findings:[],limited:false}}});expect(session.revision).toBeUndefined();
 }finally{session.close()}
});
test("advancing fake-worker responses extend initial open and later export has no new deadline",async()=>{
 mode="progress";const session=new EditionSession("IFC2X3",new Blob(["source"]));
 try{await session.open({signal:AbortSignal.timeout(300)});expect(session.revision).toBe("r1");expect(await (await session.save({signal:AbortSignal.timeout(300)})).text()).toBe("output");expect(current.terminated).toBe(false)}finally{session.close()}
});
