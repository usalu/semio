/** 📦 Promotes the exact R352 package after its full registry passes. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {browserSuiteFiles,browserSuiteFingerprint} from "./ifc-browser-suite-evidence.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const [run,candidateDir,checkout,installed,candidate]=process.argv.slice(2);
assert.match(run??"",/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u);
for(const digest of [installed,candidate])assert.match(digest??"",/^[0-9a-f]{64}$/u);
assert.equal(browserSuiteFiles.length,393);
const directory=resolve(".cache/f/runs",run!);
const record=resolve(directory,"run.json");
const started=performance.now();
for(;;){
  const state=JSON.parse(await readFile(record,"utf8"));
  assert.equal(state.id,run);
  if(state.state!=="running"){
    assert.equal(state.state,"finished","The exact release suite did not finish successfully");
    assert.equal(state.exitCode,0,"The exact release suite did not pass");
    break;
  }
  assert.ok(performance.now()-started<1800000,"The exact release suite is still in progress");
  await Bun.sleep(8000);
}
const log=await readFile(resolve(directory,"output.log"),"utf8");
const handoff=log.split("\n").findLast(line=>line.startsWith('{"candidate":')&&line.includes('"outcomes":'));
assert.ok(handoff);
const claim=JSON.parse(handoff);
assert.equal(claim.candidate,resolve(candidateDir!));
assert.equal(claim.manifestSha256,candidate);
assert.equal(claim.caseManifest,await browserSuiteFingerprint());
assert.deepEqual(claim.outcomes,Array(14).fill(0));
const sum=(pattern:RegExp)=>[...log.matchAll(pattern)].reduce((total,match)=>total+Number(match[1]),0);
assert.equal(sum(/Ran \d+ tests? across (\d+) files?/g),browserSuiteFiles.length);
assert.equal(sum(/^\s*(\d+) fail$/gm),0);
const already=await readPinnedStandaloneIfcSite(checkout!,installed!);
assert.ok(already.size>=10);
const expected=await inspectStandaloneIfcPages(candidateDir!);
assert.equal(expected.sha256,candidate);
const result=Bun.spawn(["repo","tools","exec","--light","bun","--",resolve(import.meta.dirname,"ifc-poc-stage.ts"),
  candidateDir!,checkout!,installed!,candidate!],{stdin:"inherit",stdout:"inherit",stderr:"inherit"});
assert.equal(await result.exited,0);
const physical=await readPinnedStandaloneIfcSite(checkout!,candidate!);
assert.equal(physical.size,expected.files.length);
console.log(JSON.stringify({physical:resolve(checkout!),pin:candidate,bytes:expected.bytes,files:physical.size,
  registered:browserSuiteFiles.length,cases:sum(/^\s*(\d+) pass$/gm),assertions:sum(/^\s*(\d+) expect\(\) calls$/gm)}));
