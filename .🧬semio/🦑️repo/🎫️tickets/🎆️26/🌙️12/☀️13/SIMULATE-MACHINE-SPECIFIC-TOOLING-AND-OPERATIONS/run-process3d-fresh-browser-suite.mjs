import assert from "node:assert/strict";
import {join} from "node:path";
const port=process.argv[2]??"6024", waitMinutes=Number(process.argv[3]??"90");
assert(Number.isFinite(waitMinutes)&&waitMinutes>0,"Expected a positive browser wait duration.");
const deadline=Date.now()+waitMinutes*60_000;
const origin="http://127.0.0.1:"+port;
while(true){
    const ready=await fetch(origin,{signal:AbortSignal.timeout(2000)}).then(r=>r.ok,()=>false);
    if(ready)break;
    assert(Date.now()<deadline,"Dev endpoint stayed unavailable.");
    await Bun.sleep(2000);
}
const url=origin+"/?example=demo&role=editor";
const cases=[
    ["process3d-retained-browser-check.mjs", {PROCESS3D_REQUIRE_ROUTED:"1",PROCESS3D_REQUIRE_PLUNGE:"1"}],
    ["process3d-new-machines-browser.mjs", {}],
    ["process3d-concrete-machines-browser.mjs", {}],
    ["plunge-world-browser.mjs", {}],
];
let failures=0;
for(const [file,env] of cases){
    console.log("Browser case "+file);
    const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(import.meta.dir,file),url],{env:{...process.env,...env},stdout:"inherit",stderr:"inherit"});
    if(await child.exited!==0)failures++;
}
assert.equal(failures,0);
