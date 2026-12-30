import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { DatabaseSync } from "node:sqlite";
import assert from "node:assert/strict";

const root = "/Users/ueli/Documents/semio/";
const engine = root + "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
const receipt = JSON.parse(await readFile(new URL("./🗑️generated/request-activation-g1-server.json", import.meta.url), "utf8"));
const row = receipt.result.rows.find(row => row.path.endsWith("🧵️request-activation/🟦️.ts"));
assert.ok(receipt.ok && row && row.bytes === 4543);
const source = Buffer.from(row.base64, "base64");
const digest = createHash("sha256").update(source).digest("hex");
assert.equal(source.length, row.bytes);
assert.equal(digest, "c11a4a3b9c27a58f2f95a967b8b266099794852372b9c14a80d96e1e24e534e0");
const leaf = source.toString("utf8");
for (const landmark of [
  "export class SharedRequestActivation<T,K=void>",
  "constructor(start:(key:K,mode:\"normal\"|\"deferred\")=>Promise<T>,cancel:()=>void)",
  "ensure(signal?:AbortSignal,key?:K,mode:\"normal\"|\"deferred\"=\"normal\"):Promise<T>",
  "async retire():Promise<T|undefined>",
  "if(!pending.waiters.size&&!pending.cancelled){pending.cancelled=true;this.cancel();}",
  "if(pending.cancelled&&!this.closed)this.cancel()",
  "export class InvocationCancellationScope",
  "export function trustCapturedRequest",
  "export function isCapturedRequest"
]) assert.ok(leaf.includes(landmark), landmark);
const react = await readFile(engine + "🧱️elements/🔌️PluginRuntime/🪢️handle-scope/🟦️.ts", "utf8");
const wgpu = await readFile(engine + "🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/📞️extension-and-request-actors/🟦️.ts", "utf8");
for (const [label, text, patterns] of [
  ["react", react, ["import { SharedRequestActivation }", "new SharedRequestActivation(async () =>", "shared.ensure(signal)", "shared.retire().then(actorId =>", "teardownPluginActor(actorId)"]],
  ["wgpu", wgpu, ["import { SharedRequestActivation }", "new SharedRequestActivation<string, string>(async capability =>", "shared.ensure(signal, capability)", "shared.retire().then(actorId =>", "requestOwner.release()"]]
]) for (const pattern of patterns) assert.ok(text.includes(pattern), label + ": " + pattern);

const db = new DatabaseSync(":memory:");
db.exec(`CREATE TABLE waiters(id INTEGER PRIMARY KEY, active INTEGER NOT NULL);
CREATE TABLE state(starts INTEGER NOT NULL, cancels INTEGER NOT NULL, cancelled INTEGER NOT NULL, closed INTEGER NOT NULL);
INSERT INTO state VALUES(1,0,0,0);
INSERT INTO waiters VALUES(1,1),(2,1);`);
const abort = db.prepare(`UPDATE waiters SET active=0 WHERE id=?`);
const cancelLast = db.prepare(`UPDATE state SET cancelled=1,cancels=cancels+1 WHERE cancelled=0 AND NOT EXISTS(SELECT 1 FROM waiters WHERE active=1)`);
const state = () => db.prepare("SELECT * FROM state").get();
abort.run(1); cancelLast.run(); assert.equal(state().cancels,0);
abort.run(2); cancelLast.run(); assert.equal(state().cancels,1);
db.exec("UPDATE state SET cancels=cancels+1 WHERE cancelled=1 AND closed=0");
assert.equal(state().cancels,2);
db.exec(`CREATE TABLE claims(instance INTEGER, signal TEXT, active INTEGER);
INSERT INTO claims VALUES(1,'first',1),(2,'sibling',1);
UPDATE claims SET active=0 WHERE instance=1;`);
assert.equal(JSON.stringify(db.prepare("SELECT instance, active FROM claims ORDER BY instance").all().map(row=>[row.instance,row.active])), JSON.stringify([[1,0],[2,1]]));
db.close();
console.log("c11 bytes and local API landmarks match; SQLite model checks first/last abort, late-success cleanup, and instance isolation. Static/model evidence only.");
