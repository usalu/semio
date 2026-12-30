import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import { scanTypedOperationPages, typedOperationAcknowledgements } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import fixture from "./typed-effect-ack-timeline.json";
const db = new Database(":memory:");
const oracle = db.query(`WITH RECURSIVE events AS (SELECT CAST(key AS INTEGER) AS n, value AS step FROM json_each(?)), walk(n,effect,page,ack,terminal,ready) AS (SELECT -1,0,0,0,'none',1 UNION ALL SELECT events.n, CASE WHEN step='effect' THEN 1 ELSE effect END, CASE WHEN step='page' THEN 1 ELSE page END, CASE WHEN step='ack' AND page THEN 1 ELSE ack END, CASE WHEN step='success' AND ack THEN 'success' WHEN step='refusal' AND ack THEN 'refusal' ELSE terminal END, CASE WHEN step='listener-refuses' THEN 0 WHEN step='listener-accepts' THEN 1 ELSE ready END FROM walk JOIN events ON events.n=walk.n+1) SELECT CASE WHEN effect AND terminal='refusal' THEN 'retired' WHEN effect AND terminal='success' AND ready THEN 'delivered' WHEN effect AND terminal='success' THEN 'held' ELSE 'blocked' END AS disposition FROM walk ORDER BY n DESC LIMIT 1`);
for (const row of fixture.cases) {
  const state = { effect:false, page:false, ack:false, terminal:"none", ready:true };
  for (const step of row.steps) {
    if (step === "effect") state.effect = true;
    else if (step === "page") state.page = true;
    else if (step === "ack" && state.page) state.ack = true;
    else if (step === "success" && state.ack) state.terminal = "success";
    else if (step === "refusal" && state.ack) state.terminal = "refusal";
    else if (step === "listener-refuses") state.ready = false;
    else if (step === "listener-accepts") state.ready = true;
  }
  const actual = state.effect && state.terminal === "refusal" ? "retired" : state.effect && state.terminal === "success" ? state.ready ? "delivered" : "held" : "blocked";
  assert.equal(actual, row.expect, row.name);
  assert.equal((oracle.get(JSON.stringify(row.steps)) as {disposition:string}).disposition, row.expect, row.name);
}
const magic = new TextEncoder().encode("semio.typed-operation-page.v1\0");
function page(operation: bigint) {
  const bytes = new Uint8Array(magic.length + 30); bytes.set(magic);
  const view = new DataView(bytes.buffer, magic.length); view.setUint32(0, 7, true); view.setBigUint64(4, operation, true); view.setBigUint64(12, 2n, true); view.setUint32(20, 3, true); view.setUint8(24, 1); view.setUint8(25, 6); view.setUint32(26, 0, true);
  return {tag:"send-message",val:{target:{tag:"shell",val:7},payload:bytes}};
}
const effect = {tag:"dispatch-action", val:{req:81n,params:{action:"flowEvalTick",args:undefined,delayMs:0n}}};
assert.equal(typedOperationAcknowledgements({effects:[effect]}).length, 0);
const scan = scanTypedOperationPages([page(9007199254740993n)]);
assert.equal(scan.acknowledgements.length, 1);
assert.equal(scan.pages[0]!.token.operation, 9007199254740993n);
assert.equal(scan.kept.length, 0);
const foreign = scanTypedOperationPages([page(9007199254740994n)]);
assert.equal(foreign.acknowledgements.length, 1);
assert.notEqual(foreign.pages[0]!.token.operation, scan.pages[0]!.token.operation);
db.close();
console.log("Validated", fixture.cases.length, "proposed timelines against SQLite; actual shared scanner ACKs a visible page without its effect.");
