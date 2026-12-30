import assert from "node:assert/strict";
import { test } from "bun:test";
import { acceptExactPagesCandidate, pagesAcceptanceSteps, readFreshTouchWitnessV1, recheckFreshTouchWitnessV1 } from "./promote-accepted-jack-site";
import {createHash} from "node:crypto";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import fixture from "./fresh-editor-preflight.json" with {type:"json"};
import {Database} from "bun:sqlite";

test("the Pages install is the last operation after all release gates", async () => {
  const calls: string[] = [];
  await acceptExactPagesCandidate(async () => { calls.push("verify"); }, async step => { calls.push(step); }, async () => { calls.push("install"); });
  assert.deepEqual(calls, ["verify", ...pagesAcceptanceSteps.flatMap(step => [step, "verify"]), "install"]);
});

test("promotion refuses historical, missing, altered or wrong-site touch evidence",async()=>{
 const generated=join(import.meta.dirname,"🗑️generated"),reportDir=await mkdtemp(join(generated,"fresh-editor-preflight-")),attestation=join(reportDir,"attestation.json"),touchPath=join(reportDir,"mobile-touch.json"),site=join(generated,"candidate"),siteId=fixture.siteId,manifest="b".repeat(64),digest=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex"),touch=Buffer.from(JSON.stringify({...fixture.touch,site,siteId,manifestSha256:manifest})),row={schema:"semio.jack.fresh-editor-attestation/v1",site,siteId,touchReport:touchPath,touchReportSha256:digest(touch),touchManifestSha256:manifest},log=JSON.stringify({result:"passed",attestation})+"\n";
 const editorPath=join(reportDir,"full-editor-touch.json"),editorFixtureBytes=await readFile(join(import.meta.dirname,"full-editor-touch.json")),editorFixture=JSON.parse(editorFixtureBytes.toString("utf8"));
 const editor={schema:"semio.jack.full-editor-touch/v1",site,siteId,manifestSha256:manifest,fixtureSha256:digest(editorFixtureBytes),browser:"chromium",viewport:editorFixture.viewport,emulatedTouch:true,renderer:"cpu-fallback",editorName:editorFixture.editorName,query:editorFixture.query,resultColumn:editorFixture.resultColumn,queryCompleted:true,resultCell:"b",initialSelection:{selectedIds:[]},selected:{selectedIds:["a"]}};
 const editorBytes=Buffer.from(JSON.stringify(editor)),both={...row,editorTouchReport:editorPath,editorTouchReportSha256:digest(editorBytes)};
 try{
  await writeFile(touchPath,touch);await writeFile(editorPath,editorBytes);await writeFile(attestation,JSON.stringify(both));
  const db=new Database(":memory:");try{const oracle=db.query("select json_extract(?1,'$.site') as site,json_extract(?1,'$.siteId') as siteId,json_extract(?1,'$.manifestSha256') as manifest");assert.deepEqual(oracle.get(touch.toString()),{site,siteId,manifest})}finally{db.close()}
  const witness=await readFreshTouchWitnessV1(log,{generated,site,siteId,manifestSha256:manifest});await recheckFreshTouchWitnessV1(witness);
  await assert.rejects(readFreshTouchWitnessV1("",{generated,site,siteId,manifestSha256:manifest}));await assert.rejects(readFreshTouchWitnessV1(log+log,{generated,site,siteId,manifestSha256:manifest}));
  for(const bad of [row,{schema:row.schema,site,siteId},{...both,touchReportSha256:"f".repeat(64)},{...both,editorTouchReportSha256:"f".repeat(64)},{...both,siteId:"0".repeat(16)},{...both,touchReport:join(generated,"other.json")},{...both,editorTouchReport:join(generated,"other.json")}]){await writeFile(attestation,JSON.stringify(bad));let installed=false;await assert.rejects(acceptExactPagesCandidate(async()=>{},async step=>{if(step==="fresh-editor")await readFreshTouchWitnessV1(log,{generated,site,siteId,manifestSha256:manifest})},async()=>{installed=true}));assert.equal(installed,false);}
  const wrongTouch=Buffer.from(JSON.stringify({...fixture.touch,site,siteId,manifestSha256:"f".repeat(64)}));await writeFile(touchPath,wrongTouch);await writeFile(attestation,JSON.stringify({...both,touchReportSha256:digest(wrongTouch)}));await assert.rejects(readFreshTouchWitnessV1(log,{generated,site,siteId,manifestSha256:manifest}));await writeFile(touchPath,touch);
  await writeFile(attestation,JSON.stringify(both));await rm(touchPath);await assert.rejects(readFreshTouchWitnessV1(log,{generated,site,siteId,manifestSha256:manifest}));await writeFile(touchPath,touch);
  await rm(editorPath);await assert.rejects(readFreshTouchWitnessV1(log,{generated,site,siteId,manifestSha256:manifest}));
  const wrongEditor=Buffer.from(JSON.stringify({...editor,queryCompleted:false}));await writeFile(editorPath,wrongEditor);await writeFile(attestation,JSON.stringify({...both,editorTouchReportSha256:digest(wrongEditor)}));
  await assert.rejects(readFreshTouchWitnessV1(log,{generated,site,siteId,manifestSha256:manifest}));
  await writeFile(editorPath,editorBytes);await writeFile(attestation,JSON.stringify(both));
  const held=await readFreshTouchWitnessV1(log,{generated,site,siteId,manifestSha256:manifest}),calls:string[]=[];
  await assert.rejects(acceptExactPagesCandidate(async()=>{if(calls.includes("fresh-editor"))await recheckFreshTouchWitnessV1(held)},async step=>{calls.push(step);if(step==="fresh-editor")await writeFile(touchPath,Buffer.from("changed"))},async()=>{calls.push("install")}));assert.equal(calls.includes("install"),false);
  assert.notDeepEqual(await readFile(touchPath),touch);
  await writeFile(touchPath,touch);await writeFile(editorPath,Buffer.from("changed"));await assert.rejects(recheckFreshTouchWitnessV1(held));
 }finally{await rm(reportDir,{recursive:true,force:true})}
});

test("a failed browser check or changed manifest prevents installation", async () => {
  for (const changed of [false, true]) {
    const calls: string[] = [];
    let lastStep = "";
    await assert.rejects(acceptExactPagesCandidate(async () => {
      if (changed && lastStep === "guide-firefox") throw Error("changed");
    }, async step => {
      lastStep = step;
      calls.push(step);
      if (!changed && step === "guide-firefox") throw Error("browser");
    }, async () => { calls.push("install"); }), changed ? /changed/ : /browser/);
    assert.equal(calls.at(-1), "guide-firefox");
    assert.equal(calls.includes("install"), false);
  }
});
