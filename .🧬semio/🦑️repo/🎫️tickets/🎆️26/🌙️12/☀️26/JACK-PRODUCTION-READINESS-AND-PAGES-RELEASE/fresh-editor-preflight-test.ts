import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { checkIdentity, checkReport, checkDecodedCore, checkObserverIdentity, observedEditorAttestation, checkTouchReport, readTouchReportV1 } from "./fresh-editor-preflight.ts";
import {Database} from "bun:sqlite";
const f=JSON.parse(await readFile(new URL("./fresh-editor-preflight.json",import.meta.url),"utf8"));
const paths={generated:f.generated,outputRoot:f.outputRoot,site:f.outputRoot,rawComponent:f.rawComponent,transpileReceipt:f.transpileReceipt,componentSources:f.generated+"/sources.json",sourceSnapshotDigest:"e".repeat(64)};
const a={schema:"semio.jack.fresh-editor-attestation/v1",runId:"session:18438",exitCode:0,completedAt:"2026-12-27T00:00:00.000Z",...paths,sourceSnapshotRoot:paths.generated,sourceTreeDigest:f.source,rawComponentSha256:f.raw,componentReceiptSha256:f.component,transpileReceiptSha256:f.transpile,componentSourcesSha256:"d".repeat(64),siteId:f.siteId,command:["repo","dev","browser-site","trinity-jack","release","--component-source="+paths.sourceSnapshotDigest,"--site-output="+f.outputRoot]};
const c={schema:"semio.plugin.component-receipt/v1",pluginId:"trinity",packageId:"semio:trinity",profile:"release",target:"wasm32-wasip2",sourceTreeDigest:f.source,wasmSha256:f.raw};
const m={version:1,site:f.siteId,files:[{path:"🔌️plugin-modules/🔱️trinity/semio_hub_trinity_component.core.wasm.gz.bin",sha256:f.primary},{path:"🔌️plugin-modules/🔱️trinity/🧾️receipt.json",sha256:f.component}]};
const hashes={componentReceipt:f.component,transpileReceipt:f.transpile,componentSources:a.componentSourcesSha256};
const check=(x=a,y=c,z=m,p=paths,h=hashes)=>checkIdentity(x,y,z,p,h);
check();
checkDecodedCore("a".repeat(64));
assert.throws(()=>checkDecodedCore("dfc7f0912ee460eb13e3cb41fef2ff1b1b0c7dcef0afd58cb39ffd8adb6cf93e"));
const bad=[
 ()=>check({...a,exitCode:1}),
 ()=>check({...a,runId:""}),
 ()=>check({...a,sourceTreeDigest:"f".repeat(64)}),
 ()=>check({...a,sourceSnapshotDigest:a.sourceTreeDigest}),
 ()=>check({...a,sourceSnapshotRoot:"relative"}),
 ()=>check({...a,command:a.command.slice(0,-1)}),
 ()=>check({...a,command:[...a.command.slice(0,5),"--component-source="+"f".repeat(64),a.command[6]]}),
 ()=>check({...a,rawComponentSha256:"52cc9805e7d8adff31d7fedb923b4c14a559d71509a6a09e7167436c81a619ee"},{...c,wasmSha256:"52cc9805e7d8adff31d7fedb923b4c14a559d71509a6a09e7167436c81a619ee"}),
 ()=>check(a,c,{...m,files:[{...m.files[0],sha256:"401c4d0e6f480fbb0b923705660fa61d146ed51e36ac4d9dda4adba0c0c5c18e"},m.files[1]]}),
 ()=>check(a,c,{...m,files:[m.files[1]]}),
 ()=>check(a,c,{...m,files:[m.files[0]]}),
 ()=>check(a,c,{...m,site:"0".repeat(16)}),
 ()=>check({...a,transpileReceiptSha256:"0".repeat(64)}),
 ()=>check({...a,componentReceiptSha256:"0".repeat(64)}),
 ()=>check({...a,componentSourcesSha256:"0".repeat(64)}),
 ()=>check({...a,command:[...a.command.slice(0,5),"/outside","--build"]}),
 ()=>check({...a,outputRoot:"/outside"},c,m,{...paths,outputRoot:"/outside"}),
 ()=>check({...a,site:"/outside"},c,m,{...paths,site:"/outside"}),
 ()=>check(a,{...c,profile:"debug"}),
];
for(const test of bad) assert.throws(test);
const terminal = { id: a.runId, state: "finished", exitCode: 0, finishedAtMs: Date.parse(a.completedAt) };
const manifestSha256 = "b".repeat(64);
const touch={...f.touch,site:a.site,siteId:a.siteId,manifestSha256};
checkTouchReport(touch,a.site,a.siteId,manifestSha256);
const db=new Database(":memory:");try{const oracle=db.query("select json_extract(?1,'$.site') as site,json_extract(?1,'$.siteId') as siteId,json_extract(?1,'$.manifestSha256') as manifest");assert.deepEqual(oracle.get(JSON.stringify(touch)),{site:a.site,siteId:a.siteId,manifest:manifestSha256})}finally{db.close()}
for(const bad of [null,{}, {...touch,site:"/outside"},{...touch,siteId:"0".repeat(16)},{...touch,manifestSha256:"f".repeat(64)},{...touch,emulatedTouch:false},{...touch,viewport:{width:1280,height:800}},{...touch,keyboard:false},{...touch,locale:"en"},{...touch,node:"wrong"},{...touch,edge:"wrong"},{...touch,wasmRequests:[]}])assert.throws(()=>checkTouchReport(bad,a.site,a.siteId,manifestSha256));
const witness = { schema: "semio.jack.browser-site-observer/v1", runId: a.runId, site: a.site, siteId: a.siteId, innerArgv: a.command, sourceSnapshotDigest: a.sourceSnapshotDigest, manifestSha256, repoRecord: terminal };
checkObserverIdentity(a, witness, terminal, manifestSha256);
const derived = observedEditorAttestation(witness, c, { ...paths, sourceSnapshotRoot: paths.generated }, hashes);
assert.deepEqual(derived, a);
assert.notEqual(observedEditorAttestation(witness, { ...c, sourceTreeDigest: "f".repeat(64) }, { ...paths, sourceSnapshotRoot: paths.generated }, hashes).sourceTreeDigest, derived.sourceTreeDigest);
for (const modified of [
  { runId: "other-run" },
  { site: "/outside" },
  { siteId: "f".repeat(16) },
  { sourceSnapshotDigest: "f".repeat(64) },
  { innerArgv: a.command.slice(0, -1) },
  { manifestSha256: "f".repeat(64) },
  { repoRecord: { ...terminal, exitCode: 1 } },
]) assert.throws(() => checkObserverIdentity(a, { ...witness, ...modified }, terminal, manifestSha256));
assert.throws(() => checkObserverIdentity({ ...a, completedAt: "2026-12-27T00:01:00Z" }, witness, terminal, manifestSha256));
const selected=["boot.first-visit","type.run-at-once","type.run-at-once-button","type.run-at-once-text-kept"];
const report={target:f.site,gpu:false,results:selected.map(step=>({step,state:"passed"}))};
checkReport(report,f.site);
assert.throws(()=>checkReport({...report,results:report.results.slice(1)},f.site));
assert.throws(()=>checkReport({...report,results:report.results.map((r,i)=>i? r:{...r,state:"needs a person"})},f.site));
assert.throws(()=>checkReport({...report,target:"/outside"},f.site));
assert.throws(()=>checkReport({...report,gpu:true},f.site));

const {mkdtemp,mkdir,writeFile,realpath,unlink,rmdir,lstat,rm}=await import("node:fs/promises");
const {join,dirname}=await import("node:path");
const {fileURLToPath}=await import("node:url");
const {createHash}=await import("node:crypto");
const {spawnSync}=await import("node:child_process");
const ticket=dirname(fileURLToPath(import.meta.url));
const generated=await realpath(join(ticket,"🗑️generated"));
const touchDir=await mkdtemp(join(generated,"touch-refusal-")),touchPath=join(touchDir,"mobile-touch.json");
try{await assert.rejects(readTouchReportV1(touchPath,a.site,a.siteId,manifestSha256),{code:"ENOENT"});await writeFile(touchPath,JSON.stringify(touch));assert.ok((await readTouchReportV1(touchPath,a.site,a.siteId,manifestSha256)).length>0);await writeFile(touchPath,JSON.stringify({...touch,manifestSha256:"f".repeat(64)}));await assert.rejects(readTouchReportV1(touchPath,a.site,a.siteId,manifestSha256));}finally{await unlink(touchPath).catch(()=>{});await rmdir(touchDir)}
const touchSite=await mkdtemp(join(generated,"touch-site-")),probeDir=await mkdtemp(join(generated,"fresh-editor-preflight-")),probeReport=join(probeDir,"mobile-touch.json"),fixtureBytes=Buffer.from("fixture\n"),fixtureHash=createHash("sha256").update(fixtureBytes).digest("hex");
try{await writeFile(join(touchSite,"x.txt"),fixtureBytes);await writeFile(join(touchSite,"semio-site.json"),JSON.stringify({version:1,site:"0123456789abcdef",bytes:fixtureBytes.length,files:[{path:"x.txt",bytes:fixtureBytes.length,sha256:fixtureHash}]}));const probe=()=>spawnSync("repo",[join(ticket,"fresh-mobile-touch.ts"),touchSite,"fedcba9876543210",probeReport],{encoding:"utf8"});let failed=probe();assert.notEqual(failed.status,0);assert.match(failed.stderr+failed.stdout,/Site identity differs/);await assert.rejects(lstat(probeReport),{code:"ENOENT"});await writeFile(probeReport,"existing");failed=probe();assert.notEqual(failed.status,0);assert.match(failed.stderr+failed.stdout,/Touch report already exists/);}finally{await rm(touchSite,{recursive:true,force:true});await rm(probeDir,{recursive:true,force:true})}
const root=await mkdtemp(join(generated,"preflight-refusal-")), site=await mkdtemp(join(generated,"preflight-site-"));
const raw=join(root,"component.wasm"), transpile=join(root,"transpile.json"), sources=join(root,"sources.json");
const sub=join(site,"🔌️plugin-modules","🔱️trinity");await mkdir(sub,{recursive:true});
const cb=JSON.stringify(c), tb="{}", digest=(x:string)=>createHash("sha256").update(x).digest("hex");
await writeFile(join(sub,"🧾️receipt.json"),cb);await writeFile(raw,"raw");await writeFile(transpile,tb);
await writeFile(sources,"{}");
await writeFile(join(site,"semio-site.json"),JSON.stringify({...m,files:[{...m.files[0],sha256:"401c4d0e6f480fbb0b923705660fa61d146ed51e36ac4d9dda4adba0c0c5c18e"},{...m.files[1],sha256:digest(cb)}]}));
await writeFile(site+"-observer.json",JSON.stringify({...witness,site,innerArgv:[...a.command.slice(0,6),"--site-output="+site]}));
const result=spawnSync("repo",[join(ticket,"fresh-editor-preflight.ts"),site,transpile,raw,root,sources,a.sourceSnapshotDigest],{encoding:"utf8"});
assert.notEqual(result.status,0);assert.match(result.stderr+result.stdout,/Retained primary core/);assert.doesNotMatch(result.stderr+result.stdout,/Running .*stage-pages|Running .*acceptance|Running .*cancel-probe/);
const missing=spawnSync("repo",[join(ticket,"fresh-editor-preflight.ts"),site,join(root,"missing.json"),raw,root,sources,a.sourceSnapshotDigest],{encoding:"utf8"});
assert.notEqual(missing.status,0);assert.doesNotMatch(missing.stderr+missing.stdout,/Running .*stage-pages|Running .*acceptance|Running .*cancel-probe/);
await writeFile(join(site,"semio-site.json"),JSON.stringify({...m,files:[m.files[0],{...m.files[1],sha256:digest(cb)}]}));
const unowned=spawnSync("repo",[join(ticket,"fresh-editor-preflight.ts"),site,transpile,raw,root,sources,a.sourceSnapshotDigest],{encoding:"utf8"});
assert.notEqual(unowned.status,0);
assert.match(unowned.stderr+unowned.stdout,/verify-component-snapshot\.ts failed/);
assert.doesNotMatch(unowned.stderr+unowned.stdout,/Running .*stage-pages|Running .*acceptance|Running .*cancel-probe/);
console.log("preflight identity, report and command refusal fixtures passed without browser");

