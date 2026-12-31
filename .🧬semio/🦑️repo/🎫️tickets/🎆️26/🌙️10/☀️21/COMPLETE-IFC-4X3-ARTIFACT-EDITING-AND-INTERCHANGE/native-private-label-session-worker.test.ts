/** 🧪 Actual virtual EditionSession and an isolated real worker perform bounded source/replay checks. */
import {afterAll,expect,test} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import lock from "./ifc-webifc-oracle-lock.json";
import {registerLabelSessionV1} from "./native-private-label-session-overlay";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),target={product:44n,relation:50n,set:49n,property:47n};
const g=globalThis as any,RealWorker=g.Worker,oldDocument=g.document,workers:any[]=[];
class IsolatedWorker {constructor(){const worker=new RealWorker(new URL("./native-private-label-thread-entry.ts",import.meta.url),{type:"module"});workers.push(worker);return worker}}
g.Worker=IsolatedWorker;g.document={documentElement:{dataset:{ifcWorkerVersion:"0123456789abcdef"}}};
registerLabelSessionV1();
const {EditionSession}=await import(root+"/edition.ts");
afterAll(()=>{for(const worker of workers)worker.terminate();g.Worker=RealWorker;g.document=oldDocument});
const control=()=>({signal:AbortSignal.timeout(12000)});
test("isolated worker session retains, commits, exports and replays acknowledged commands",async()=>{
 const source=await Bun.file(fixture).text(),blob=new Blob([source]),session=new EditionSession("IFC2X3",blob);
 let replaySession:InstanceType<typeof EditionSession>|undefined;
 try {
  await session.open(control());
  const handle=await (session as any).holdPrivateLabelDraftV1(session.revision,target,control());
  await session.editPrivateMaterialAtRevision(session.revision!,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed concrete"},control());
  const checked=await (session as any).recheckPrivateLabelDraftV1(handle,session.revision,control());
  const change=await (session as any).applyPrivateLabelDraftV1(handle,checked.revision,"REI60",control());expect(change.value).toBe("REI60");
  const commands=session.draftCommands();expect(commands).toHaveLength(2);
  const output=await session.save(control()),expected=source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');").replace("IFCLABEL('REI30')","IFCLABEL('REI60')");
  expect(await output.text()).toBe(expected);
  const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
  const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();try{const id=api.OpenModel(new Uint8Array(await output.arrayBuffer()));try{expect(api.GetLine(id,47).NominalValue.value).toBe("REI60");expect(api.GetLine(id,52).Name.value).toBe("Changed concrete")}finally{api.CloseModel(id)}}finally{api.Dispose()}
  session.close();replaySession=new EditionSession("IFC2X3",blob,commands);await replaySession.open(control());
  expect(await (await replaySession.save(control())).text()).toBe(expected);
 } finally {session.close();replaySession?.close();for(const worker of workers)worker.terminate()}
},40000);

test("real worker discard and session replacement retire the held handle",async()=>{
 const source=await Bun.file(fixture).text(),session=new EditionSession("IFC2X3",new Blob([source]));
 try{
  await session.open(control());const first=await (session as any).holdPrivateLabelDraftV1(session.revision,target,control());
  await (session as any).discardPrivateLabelDraftV1(first,control());
  await expect((session as any).recheckPrivateLabelDraftV1(first,session.revision,control())).rejects.toThrow();
  const second=await (session as any).holdPrivateLabelDraftV1(session.revision,target,control());session.close();
  await expect((session as any).recheckPrivateLabelDraftV1(second,session.revision,control())).rejects.toThrow();
  await session.open(control());await expect((session as any).recheckPrivateLabelDraftV1(second,session.revision,control())).rejects.toThrow();
 }finally{session.close();for(const worker of workers)worker.terminate()}
},40000);
