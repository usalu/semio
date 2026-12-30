import {strict as assert} from "node:assert";
import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./react-empty-retirement.cases.json";
import commitCases from "./react-retirement-commit.cases.json";
import {admitProgramRetirementV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts";
import {quiesceSessionWorkV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";
const path=new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts",import.meta.url);
const source=await readFile(path,"utf8"),start=source.indexOf("  const requestProgramRetirement: ProgramRetirementRequestV1"),end=source.indexOf("  core.admitProgramRetirementRef.current = requestProgramRetirement;",start);
assert(start>=0&&end>start);
const js=new Bun.Transpiler({loader:"tsx"}).transformSync(source.slice(start,end))+"\nreturn requestProgramRetirement;";
const names=["useCallback","retirementReservationsRef","closeRequestRef","core","setClosePrompt","admitProgramRetirementV1","closeDocument","trackRetirement","openDocumentSessionsRef","discardedDocumentsRef","quiesceSessionWorkV1"];
const previous=new AbortController(),closeRequestRef={current:previous};let prompts=0;
const request=new Function(...names,js)((fn:unknown)=>fn,{current:new Map()},closeRequestRef,{loadedPluginsRef:{current:[]} },()=>{prompts++},admitProgramRetirementV1,()=>{},(fn:()=>Promise<unknown>)=>fn());
assert(new Ajv().validate({type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",items:{type:"object",required:["held","aborted","admitted"],additionalProperties:false,properties:{held:{type:"boolean"},aborted:{type:"boolean"},admitted:{type:"boolean"}}}}}},fixture));
const db=new Database(":memory:"),oracle=db.query("SELECT (?1 AND NOT ?2) AS admitted");
for(const row of fixture.cases){const signal=new AbortController();if(row.aborted)signal.abort();const candidate=await request([],()=>row.held,{signal:signal.signal,persist:async()=>{}});assert.equal(Boolean((oracle.get(Number(row.held),Number(row.aborted)) as {admitted:number}).admitted),row.admitted);assert.equal(candidate!==null,row.admitted);candidate?.release();}
const abort=new AbortController(),lease=await request([],()=>true,{signal:abort.signal,persist:async()=>{}});
assert(lease?.current());assert.equal(previous.signal.aborted,false);assert.equal(closeRequestRef.current,previous);assert.equal(prompts,0);
let emptyCommit=false;
assert.equal(await lease.retire(()=>{emptyCommit=true}),true);assert.equal(emptyCommit,true);lease.release();assert.equal(lease.current(),false);assert.equal(previous.signal.aborted,false);
const cancelled=await request([],()=>true,{signal:abort.signal,persist:async()=>{}});abort.abort();assert.equal(cancelled.current(),false);assert.equal(await cancelled.retire(()=>assert.fail("cancelled commitment")),false);
const expectedOrder=db.query("select key, value from json_each(?) order by key");
for (const row of commitCases) {
  const events:string[]=[];
  const instanceId=12;
  const session={pluginId:"video",instanceId,app:{id:"clip"}};
  const handle={destroyApp:async()=>{events.push("destroy");if(row.rejectDestroy)throw Error("actor disposal refused")}};
  const docs=new Map([["clip",{plugin:handle,session,clientInstanceId:"client"}]]);
  const shell={
    loadedPluginsRef:{current:[{handle}]},
    sessionWorkRef:{current:{pending:()=>0}},
    sealedInstancesRef:{current:{sealed:()=>false,seal(){},unseal(){}}},
    persistProgramDocumentRef:{current:async()=>{}},
    documentAttachmentLanesRef:{current:new Map([[handle,new Map([[instanceId,{drain:async()=>{events.push("drain")}}]])]])},
  };
  const activeRequest=new Function(...names,js)((fn:unknown)=>fn,{current:new Map()},{current:null},shell,()=>{},admitProgramRetirementV1,
    (key:string)=>{events.push("detach");docs.delete(key)},(fn:()=>Promise<unknown>)=>fn(),{current:docs},{current:new Set()},quiesceSessionWorkV1);
  const active=await activeRequest([{handle,session,name:"clip"}],()=>true);
  assert(active?.current());
  const commit=()=>{events.push("commit");if(row.rejectCommit) throw Error("publication refused")};
  if(row.rejectCommit) await assert.rejects(active.retire(commit),/publication refused/);
  else if(row.rejectDestroy) await assert.rejects(active.retire(commit),/actor disposal refused/);
  else assert.equal(await active.retire(commit),true);
  active.release();
  assert.equal(!docs.has("clip"),row.detached);
  assert.deepEqual(expectedOrder.all(JSON.stringify(events)),expectedOrder.all(JSON.stringify(row.events)));
}
{
  const events:string[]=[];
  const handles = ["first", "second"].map((id, index) => ({
    destroyApp: async () => { events.push(id); if(index === 0) throw Error("first owner could not dispose"); },
  }));
  const owners = handles.map((handle,index) => ({handle,session:{pluginId:"video",instanceId:index+1,app:{id:"clip"}},name:"clip"}));
  const shell={
    loadedPluginsRef:{current:handles.map(handle=>({handle}))},
    sessionWorkRef:{current:{pending:()=>0}},
    sealedInstancesRef:{current:{sealed:()=>false,seal(){},unseal(){}}},
    persistProgramDocumentRef:{current:async()=>{}},
    documentAttachmentLanesRef:{current:new Map()},
  };
  const requestMultiple=new Function(...names,js)((fn:unknown)=>fn,{current:new Map()},{current:null},shell,()=>{},admitProgramRetirementV1,
    ()=>{},(fn:()=>Promise<unknown>)=>fn(),{current:new Map()},{current:new Set()},quiesceSessionWorkV1);
  const active=await requestMultiple(owners,()=>true);
  await assert.rejects(active.retire(()=>events.push("commit")),/first owner could not dispose/);
  assert.deepEqual(events, ["commit", "first", "second"]);
}
db.close();
console.log("Passed actual empty admission and exact commit ordering before document retirement against SQLite");
