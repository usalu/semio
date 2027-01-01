/** 🛎️ Runs the publication preflight after the exact managed correction finishes. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {readRun} from "./ifc-r372-recovery-sidecar.ts";

const [qualification,registry,implementation,correction]=Bun.argv.slice(2);
assert.match(registry??"",/^[0-9a-f]{64}$/u);
assert.match(implementation??"",/^[0-9a-f]{64}$/u);
assert.ok(qualification&&correction);
const waitUntil=Date.now()+25*60000;
for(;;){
 const row=await readRun(correction);
 if(row.state!=="running"){
  assert.equal(row.state,"finished","Corrected qualification terminated without a passing receipt");
  assert.equal(row.exitCode,0);
  break;
 }
 assert.ok(Date.now()<waitUntil,"The managed correction is still running");
 await Bun.sleep(4000);
}
const release=resolve(import.meta.dirname,"ifc-r379-release.ts"),pins=[qualification,registry!,implementation!,correction];
const check=Bun.spawn(["repo","tools","exec","--light","bun","--",release,"--preflight",...pins],{stdout:"inherit",stderr:"inherit"});
assert.equal(await check.exited,0,"Exact integrated release preflight failed");
