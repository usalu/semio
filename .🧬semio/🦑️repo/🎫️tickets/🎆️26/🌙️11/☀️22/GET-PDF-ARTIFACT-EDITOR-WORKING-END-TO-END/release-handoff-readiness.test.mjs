import test from "node:test";
import assert from "node:assert/strict";
import { makeReceipt } from "./release-handoff-readiness.mjs";
const hash = n => n.repeat(64);
const outcome = () => ({ release:"release", site:"/stage/site", componentSha256:hash("a"), siteSha256:hash("b"), pass:true, groups:[{name:"boot",jobs:["startup"],completed:[{name:"startup",exitCode:0,evidenceSha256:hash("d")}],evidence:[{name:"startup",pass:true,sha256:hash("d")}],pass:true}] });
const authority = () => ({component:hash("a"),sha256:hash("b"),captureSha256:hash("c")});
function setup(changed) {
  const calls = []; let count = 0;
  const deps = {
    reconcile: async () => { calls.push("reconcile"); const o=outcome(); if (++count === 2) changed?.(o); return o; },
    verify: async () => { calls.push("verify"); return authority(); },
    publish: async (_, receipt) => { calls.push("publish"); return receipt; },
  };
  return {calls,deps};
}
test("a successful exact candidate is verified twice before atomic publication", async () => {
  const {calls,deps}=setup();
  const receipt=await makeReceipt({release:"release",site:"site",prefix:"run",output:"receipt"},deps);
  assert.deepEqual(calls,["reconcile","verify","reconcile","verify","publish"]);
  assert.equal(receipt.captureSha256,hash("c"));
  assert.equal(receipt.groups[0].evidence[0].sha256,hash("d"));
});
for (const [name,mutate] of [
  ["changed evidence", o => {o.groups[0].evidence[0].sha256=hash("e");}],
  ["changed component", o => {o.componentSha256=hash("e");}],
  ["changed site", o => {o.siteSha256=hash("e");}],
  ["failed group", o => {o.pass=false;}],
  ["missing group", o => {o.groups=[];}],
]) test(name+" is refused before publication", async () => {
  const {calls,deps}=setup(mutate);
  await assert.rejects(makeReceipt({release:"release",site:"site",prefix:"run",output:"receipt"},deps));
  assert.equal(calls.includes("publish"),false);
});
test("failed initial reconciliation and mismatched authority never publish", async () => {
  for (const change of ["reconcile","authority"]) {
    const {calls,deps}=setup();
    if(change==="reconcile") deps.reconcile=async()=>({...outcome(),pass:false});
    else deps.verify=async()=>({...authority(),captureSha256:"invalid"});
    await assert.rejects(makeReceipt({release:"release",site:"site",prefix:"run",output:"receipt"},deps));
    assert.equal(calls.includes("publish"),false);
  }
});

test("language-neutral readiness vectors", async () => {
  const cases=JSON.parse(await (await import("node:fs/promises")).readFile(new URL("./release-handoff-readiness-cases.json",import.meta.url),"utf8"));
  for (const fixture of cases) {
    const {deps}=setup(o => {
      if(fixture.change==="evidence") o.groups[0].evidence[0].sha256=hash("e");
      if(fixture.change==="failed") o.pass=false;
    });
    let count=0;
    if(fixture.change==="capture") deps.verify=async()=>({...authority(),captureSha256:++count===2?hash("e"):hash("c")});
    const result=await makeReceipt({release:"release",site:"site",prefix:"run",output:"receipt"},deps).then(()=>true,()=>false);
    assert.equal(result,fixture.accepted,fixture.name);
  }
});
