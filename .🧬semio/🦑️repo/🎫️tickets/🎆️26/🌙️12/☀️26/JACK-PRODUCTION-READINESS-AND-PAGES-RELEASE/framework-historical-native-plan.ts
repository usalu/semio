import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { rustClassifyV1, rustGraphUnionV1, rustGraphYieldingV1, rustOwnersOfPathV1, rustPlanV1, rustScopeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🟦️.ts";
import { rustSourcePortV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🚦️gate/🟦️.ts";
import { rustLockSelectionV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🔒️lock/🟦️.ts";

const root = process.cwd(), generated = join(import.meta.dirname, "🗑️generated"), path = "🧰️framework/Cargo.lock";
const history = "/Users/ueli/.l/3f08/warm-1";
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
async function pinned(file: string, hash: string) {
  const bytes = await readFile(file);
  assert.equal(sha(bytes), hash, file);
  return bytes;
}
const oldReceipt = JSON.parse((await pinned(join(generated,"nu-framework-lock-receipt.json"),"b4ffe4018cd1b2e65267d2ba2f3c8f95fa468d9285d3402902d4ab36165b1e21")).toString());
const liveReceipt = JSON.parse((await pinned(join(generated,"framework-live-lock-checked-951e892c9e26.json"),"0fc34fc859754b4add95cad468a19103caa39a09181d9b47f9abc16de1f74d72")).toString());
async function verify(root: string, pins: readonly { path: string; sha256: string }[]) {
  for (const pin of pins) await pinned(join(root,pin.path),pin.sha256);
}
const before = await pinned(join(generated,"nu","base",oldReceipt.base),oldReceipt.base);
const after = await pinned(join(root,path),oldReceipt.candidate);
await verify(history,oldReceipt.pins);
await verify(root,liveReceipt.inputs);
console.log("Rebuilding historical and current Rust graphs from retained source.");
const oldGraph = await rustGraphYieldingV1(history,{tick:(done,total)=>{if(done%2000===0)console.log("Historical Rust inputs",done,total)}});
const liveGraph = await rustGraphYieldingV1(root,{tick:(done,total)=>{if(done%2000===0)console.log("Current Rust inputs",done,total)}});
function calculate(graph: typeof oldGraph, directory: string) {
  const port = rustSourcePortV1(directory,graph,undefined,false);
  const owners = rustOwnersOfPathV1(path,graph).crates;
  const seeds = rustLockSelectionV1(before.toString(),after.toString(),owners);
  const changes = rustClassifyV1({graph,paths:[path],before:()=>before,after:()=>after,items:crate=>port.items(crate),selections:new Map([[path,seeds]])});
  const scope = rustScopeV1(graph,changes,port);
  const groups = rustPlanV1(graph,scope);
  const cases = (groups: readonly (typeof groups)[number][]) => [...new Set(groups.flatMap(group=>group.crates.map(crate=>JSON.stringify([group.workspace,group.family??null,crate]))))].sort();
  return { seeds, count:scope.touched.length+scope.dependents.length, cases:cases(groups), groups:groups.length };
}
const historical = calculate(oldGraph,history);
const union = calculate(rustGraphUnionV1(oldGraph,liveGraph),root);
const unionCases = new Set(union.cases);
const absent = historical.cases.filter(row=>!unionCases.has(row));
await verify(history,oldReceipt.pins);
await verify(root,liveReceipt.inputs);
await pinned(join(root,path),oldReceipt.candidate);
const result = { historicalSeeds:historical.seeds, historicalCrates:historical.count, historicalGroups:historical.groups, unionCrates:union.count, unionGroups:union.groups, absent, historicalCases:historical.cases, unionCases:union.cases };
console.log(JSON.stringify({ historicalSeeds:historical.seeds.length, historicalCrates:historical.count,historicalGroups:historical.groups,unionCrates:union.count,unionGroups:union.groups,absent:absent.length }));
assert.equal(historical.count,4346,"Retained graph did not reproduce historical gate scope");
assert.equal(historical.groups,516,"Retained graph did not reproduce historical gate groups");
await writeFile(join(generated,"framework-historical-native-plan.json"),JSON.stringify(result,null,2)+"\n",{flag:"wx"});
