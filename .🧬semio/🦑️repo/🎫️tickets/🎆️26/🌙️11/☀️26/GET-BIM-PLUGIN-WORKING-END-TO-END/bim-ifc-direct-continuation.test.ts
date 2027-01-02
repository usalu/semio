import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { test } from "bun:test";
import { Database } from "bun:sqlite";
import approvalCases from "./bim-ifc-direct-continuation.vectors.json";
import {establishedNativeFollowups} from "./bim-release-successor.ts";
import {repairedSuccessorSourceLayersV1} from "./bim-repaired-release-layers.ts";
import { inspectBimIfcDirectContinuationV1, runBimIfcDirectContinuationV1 } from "./bim-ifc-direct-continuation.ts";

const folder=import.meta.dirname;
const workspace=process.cwd();
const generated=join(folder,"🗑️generated");
const sourcePin="11ee309f406c95cbf112c7ba8ec810dcac07810c88033397afe5377387a3c7d0";
const selection="66996cce4c4ac6e325b255363c6b0c96d63738a796b3a6b36ec3490676f5a87a";
const reportPin="63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a";
const launcherPin="25ed5c3d738f83819ed7f23a77f3f3a16148206e84644dcc6f3acba32810a49b";
const digest=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const bytes=(value:unknown)=>Buffer.from(JSON.stringify(value));
const base=join(generated,"bim-candidate-source.json");
const layers=repairedSuccessorSourceLayersV1(folder,selection).slice(0,5);
const input=()=>({folder,workspace,reportPin,launcherPin,signal:new AbortController().signal});

async function fixture() {
  const anchor=JSON.parse(await readFile(join(generated,"anw-source.json"),"utf8"));
  const events:string[]=[];
  const files=new Map<string,Uint8Array>();
  const owned=new Set([base,...layers.map(layer=>layer.output)]);
  const baseReceipt={
    schema:"semio.bim.candidate-source/v1",digest:"1".repeat(64),origin:folder,root:folder,sourceCut:sourcePin,
    closure:anchor.closure,reportPin,reviewPin:"f798f3a0fbe288014e0e2a422db3cff93ed65a205c8d045b582696cebc412f5a",
    followups:establishedNativeFollowups,
  };
  const writer=join(generated,"bim-lock-continuation-owner");
  const watch=join(generated,"bim-ifc-successor-watch-owner");
  const read=async(path:string)=>owned.has(path)?files.get(path):readFile(path).catch(error=>{
    if(error.code==="ENOENT")return undefined;
    throw error;
  });
  const held=new Set<string>();
  const ports={
    read,
    async lease<T>(path:string,body:()=>Promise<T>) {
      if(held.has(path))throw Error("Lease already held: "+basename(path));
      held.add(path);
      events.push(path===watch?"watch-start":"write-start");
      try { return await body(); }
      finally { held.delete(path);events.push(path===watch?"watch-end":"write-end"); }
    },
    async execute(script:string,args:string[]) {
      if(script==="bim-candidate-assembly.ts"){
        assert.ok(held.has(writer));events.push("base");
        files.set(base,bytes(baseReceipt));return;
      }
      if(script==="bim-ifc-successor-handoff.ts"){
        assert.ok(held.has(watch) && !held.has(writer),"Caller held the final launcher's lease");
        assert.deepEqual(args,[digest(files.get(layers.at(-1)!.output)!)]);
        events.push("final");return;
      }
      assert.equal(script,"bim-candidate-layer.ts");assert.ok(held.has(writer));
      const [parentPath,parentPin,reviewPath,reviewPin,output]=args;
      const previous=files.get(parentPath!)!;
      const old=JSON.parse(Buffer.from(previous).toString("utf8"));
      const layer=layers.find(row=>row.output===output);
      assert.ok(layer && layer.review===reviewPath && layer.reviewPin===reviewPin && digest(previous)===parentPin);
      const receipt=digest(bytes({parentPin,reviewPin}));
      files.set(output!,bytes({...old,digest:digest(bytes({parentPin,reviewPin,output})),followups:[...old.followups,receipt],
        sourceLayer:{parentReceipt:parentPin,parentDigest:old.digest,reviewReceipt:reviewPin,receipt,closure:old.closure}}));
      events.push("layer-"+String(layers.indexOf(layer)+1));
    },
  };
  return {ports,events,files,held,watch,writer};
}

test("source-only handoff inherits the first five reviewed layers and invokes the full corrected release once", async()=>{
  const {ports,events}=await fixture();
  const result=await runBimIfcDirectContinuationV1(input(),ports);
  assert.deepEqual(events,["watch-start","write-start","base","layer-1","layer-2","layer-3","layer-4","layer-5","write-end","final","watch-end"]);
  assert.equal(result.previewPath,layers.at(-1)!.output);
  assert.match(result.previewPin,/^[a-f0-9]{64}$/u);
});

test("read-only inspector reports the first missing receipt and never invokes the writer", async()=>{
  const {ports}=await fixture();
  const result=await inspectBimIfcDirectContinuationV1(input(),ports.read);
  assert.equal(result.status,"waiting-source");
  if(result.status==="waiting-source")assert.equal(result.output,base);
});

test("a held watcher, aborted request or wrong launcher pin fails before manufacturing source evidence",async()=>{
  const {ports,events,held,watch}=await fixture();
  held.add(watch);
  await assert.rejects(runBimIfcDirectContinuationV1(input(),ports),/Lease already held/u);
  assert.deepEqual(events,[]);
  held.clear();
  const controller=new AbortController();
  controller.abort();
  await assert.rejects(runBimIfcDirectContinuationV1({...input(),signal:controller.signal},ports));
  assert.deepEqual(events,[]);
  await assert.rejects(runBimIfcDirectContinuationV1({...input(),launcherPin:"0".repeat(64)},ports),/launcher/i);
  assert.deepEqual(events,["watch-start","write-start","write-end","watch-end"]);
});

test("an invalid inherited parent never starts the corrected release",async()=>{
  const {ports,events,files}=await fixture();
  files.set(base,bytes({schema:"unverified"}));
  await assert.rejects(runBimIfcDirectContinuationV1(input(),ports),/reviewed release/u);
  assert.deepEqual(events,["watch-start","write-start","write-end","watch-end"]);
});

test("caller-supplied attestation never approves substitute launcher or report bytes",async()=>{
  for(const name of ["bim-ifc-successor-handoff.ts","bim-lock-verification-frozen-anw-pre-landing.json"]){
    const {ports,events}=await fixture();
    const altered=bytes({substitute:name});
    const pins=name.endsWith(".ts")?{launcherPin:digest(altered)}:{reportPin:digest(altered)};
    await assert.rejects(runBimIfcDirectContinuationV1({...input(),...pins},{
      ...ports,read:path=>path.endsWith(name)?Promise.resolve(altered):ports.read(path),
    }),/Unapproved/u);
    assert.deepEqual(events,["watch-start","write-start","write-end","watch-end"]);
  }
});

test("writer contention at final handoff fails closed and retry can use exact completed source",async()=>{
  const {ports,events,held,writer}=await fixture();
  const contender={...ports,async execute(script:string,args:string[]){
    if(script==="bim-ifc-successor-handoff.ts") {
      held.add(writer);
      try { await ports.lease(writer,()=>ports.execute(script,args)); }
      finally { held.delete(writer); }
    } else await ports.execute(script,args);
  }};
  await assert.rejects(runBimIfcDirectContinuationV1(input(),contender),/Lease already held/u);
  assert.equal(events.at(-1),"watch-end");
  assert.equal(events.includes("final"),false);
  assert.equal(held.size,0);
  const completed=await inspectBimIfcDirectContinuationV1(input(),ports.read);
  assert.equal(completed.status,"preview-ready");
  events.length=0;
  await runBimIfcDirectContinuationV1(input(),ports);
  assert.deepEqual(events,["watch-start","write-start","write-end","final","watch-end"]);
});

test("replaced launcher between source completion and execution is refused",async()=>{
  const {ports,events}=await fixture();
  let reads=0;
  await assert.rejects(runBimIfcDirectContinuationV1(input(),{
    ...ports,
    read:path=>path.endsWith("bim-ifc-successor-handoff.ts") && ++reads===2?
      Promise.resolve(bytes({changed:true})):ports.read(path),
  }),/IFC launcher differs from its pin/u);
  assert.equal(reads,2);
  assert.equal(events.at(-1),"watch-end");
  assert.equal(events.includes("final"),false);
});

test("cancellation during the last source layer prevents final launch",async()=>{
  const {ports,events}=await fixture(),controller=new AbortController();
  await assert.rejects(runBimIfcDirectContinuationV1({...input(),signal:controller.signal},{
    ...ports,
    async execute(script,args){
      await ports.execute(script,args);
      if(args[4]===layers.at(-1)!.output) controller.abort();
    },
  }),{name:"AbortError"});
  assert.equal(events.at(-1),"watch-end");
  assert.equal(events.includes("final"),false);
});

test("continuation outcomes agree with the independent SQLite approval table",async()=>{
  using database=new Database(":memory:");
  const oracle=database.query<{outcome:string},[number,number,number,number,number]>(`
    SELECT CASE
      WHEN ? THEN 'watch-held'
      WHEN ? THEN 'writer-held'
      WHEN NOT ? THEN 'launcher-refused'
      WHEN NOT ? THEN 'report-refused'
      WHEN NOT ? THEN 'parent-refused'
      ELSE 'final-called'
    END AS outcome
  `);
  for(const entry of approvalCases){
    const {ports,events,files,held,watch,writer}=await fixture();
    if(entry.watchHeld)held.add(watch);
    if(entry.writerHeld)held.add(writer);
    if(!entry.parentValid)files.set(base,bytes({schema:"unverified"}));
    const request={...input(),
      launcherPin:entry.launcherApproved?launcherPin:"0".repeat(64),
      reportPin:entry.reportApproved?reportPin:"0".repeat(64),
    };
    const outcome=await runBimIfcDirectContinuationV1(request,ports).then(()=>"final-called",error=>{
      const message=String(error);
      if(message.includes("bim-ifc-successor-watch-owner"))return "watch-held";
      if(message.includes("bim-lock-continuation-owner"))return "writer-held";
      if(message.includes("Unapproved IFC launcher"))return "launcher-refused";
      if(message.includes("Unapproved native report"))return "report-refused";
      if(message.includes("reviewed release"))return "parent-refused";
      throw error;
    });
    const check=oracle.get(Number(entry.watchHeld),Number(entry.writerHeld),Number(entry.launcherApproved),Number(entry.reportApproved),Number(entry.parentValid));
    assert.equal(check?.outcome,entry.expected);
    assert.equal(outcome,entry.expected);
    assert.equal(events.includes("final"),entry.expected==="final-called");
  }
});

test("relative ticket or workspace paths cannot create a lease",async()=>{
  const {ports,events}=await fixture();
  for(const overrides of [{folder:"relative-ticket"},{workspace:"relative-workspace"}]){
    await assert.rejects(runBimIfcDirectContinuationV1({...input(),...overrides},ports),/absolute release paths/u);
  }
  assert.deepEqual(events,[]);
});
