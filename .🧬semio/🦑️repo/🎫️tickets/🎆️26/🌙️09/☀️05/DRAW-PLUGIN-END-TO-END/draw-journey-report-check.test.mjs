/** 🧪 Checks Draw report admission against complete and interrupted journey outputs. */
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { verifyJourneyReport } from "./draw-journey-report-check.mjs";
const root = resolve(import.meta.dirname, "🗑️generated");
const fixture = JSON.parse(await readFile(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔣️.json")));
const pin = "a".repeat(64), origin = "http://127.0.0.1:6064/", png = Buffer.from([137,80,78,71,13,10,26,10,1]);
const cores = [1,2,3].map(n => ({name:`core${n}.wasm`, bytes:n, sha256:String(n).repeat(64), url:`${origin}core${n}.wasm`}));
const pixels = {width:5,height:7,digest:"b".repeat(64)};
async function environment(role) {
  const output = await mkdtemp(join(root, "report-check-"));
  const common = {locale:"en",url:`${origin}?plugin=draw`,errors:[]};
  let report;
  if (role === "editor") {
    await mkdir(join(output,"document/.semio"),{recursive:true});
    await writeFile(join(output,"document/.semio/events.semio"),"abc");
    for (const name of ["before.pdf","drawing.pdf","reopened.pdf"]) await writeFile(join(output,name),"%PDF-1.7");
    for (const name of ["rectangle.png","reload.png"]) await writeFile(join(output,name),png);
    report = {...common,steps:fixture.steps.map(step=>({step,ready:fixture.ready,locale:"en"})),documentLoads:fixture.documentLoads,persistence:{beforeEventBytes:1,eventLogBytes:3},export:{before:pixels,after:pixels,changedPixels:1},restored:pixels};
  } else {
    for (const name of ["viewer.png","zoom.png","editor.png"]) await writeFile(join(output,name),png);
    report = {...common,result:"passed",componentSha256:pin,steps:["initial-editor","viewer-visible","viewer-wheel-zoom","editor-restored"].map(step=>({step,evidence:{}})),cores:cores.map(core=>({...core,requestUrl:core.url,status:200}))};
  }
  const args = {role,locale:"en",origin,output,pin,cores,fixture};
  const save = () => writeFile(join(output,"report.json"),JSON.stringify(report));
  await save(); return {output,args,report,save};
}
for (const role of ["editor","viewer"]) test(`${role} requires completed report and unchanged artifacts`,async()=>{
  const e=await environment(role); try {
    const proof=await verifyJourneyReport(e.args); assert.match(proof.reportSha256,/^[a-f0-9]{64}$/);
    e.report.steps.pop(); await e.save(); await assert.rejects(verifyJourneyReport(e.args));
    e.report.steps.push({step:"not-a-step"}); await e.save(); await assert.rejects(verifyJourneyReport(e.args));
    e.report.failure="cancelled"; await e.save(); await assert.rejects(verifyJourneyReport(e.args));
  } finally { await rm(e.output,{recursive:true}); }
});
test("viewer rejects mismatched served core identity",async()=>{const e=await environment("viewer");try{e.report.cores[0].sha256="f".repeat(64);await e.save();await assert.rejects(verifyJourneyReport(e.args));}finally{await rm(e.output,{recursive:true});}});
test("editor rejects missing or altered event log",async()=>{const e=await environment("editor");try{await writeFile(join(e.output,"document/.semio/events.semio"),"x");await assert.rejects(verifyJourneyReport(e.args));}finally{await rm(e.output,{recursive:true});}});

test("no-op journey and failure are rejected independently",async()=>{const e=await environment("viewer");try{await rm(join(e.output,"report.json"));await assert.rejects(verifyJourneyReport(e.args));await e.save();e.report.failure="cancelled";await e.save();await assert.rejects(verifyJourneyReport(e.args));}finally{await rm(e.output,{recursive:true});}});
test("artifact replacement changes the checkpoint evidence",async()=>{const e=await environment("editor");try{const before=await verifyJourneyReport(e.args);await writeFile(join(e.output,"document/.semio/events.semio"),"xyz");const after=await verifyJourneyReport(e.args);assert.notDeepEqual(after,before);}finally{await rm(e.output,{recursive:true});}});
