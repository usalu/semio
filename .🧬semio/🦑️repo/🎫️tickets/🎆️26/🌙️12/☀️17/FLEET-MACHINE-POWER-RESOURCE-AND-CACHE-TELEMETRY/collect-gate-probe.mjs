import {mkdtempSync,mkdirSync,writeFileSync} from "node:fs";import {tmpdir} from "node:os";import {join} from "node:path";
const home=mkdtempSync(join(tmpdir(),"probe-")),entry=join(home,"entry"),directory=join(home,"mesh");
mkdirSync(entry,{recursive:true});mkdirSync(directory,{recursive:true});
process.env.HOME=home;process.env.SEMIO_FLEET_ENTRY_DIR=entry;
const m=await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs");
m.meshPolicyV1.disk.census.budgetMilliseconds=200;m.meshPolicyV1.disk.floorBytes=Number.MAX_SAFE_INTEGER;
const r=m.meshCollectV1(directory,"macos",process.env,Number.MAX_SAFE_INTEGER,Date.now(),{});
console.log(JSON.stringify({reached:r.reached,freed:r.freedBytes,before:r.freeBeforeBytes,steps:r.steps,images:r.images,emergency:r.emergency&&r.emergency.length},null,1).slice(0,3000));
const g=await m.meshGateV1("g1-peer","collect",directory,"macos");console.log(g.status,g.answer.ok,g.answer.result.reached,g.answer.result.freedBytes);
