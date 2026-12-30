import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { stripTypeScriptTypes } from "node:module";
import { DatabaseSync } from "node:sqlite";
import assert from "node:assert/strict";
import { compileFunction } from "node:vm";

const root = "/Users/ueli/Documents/semio/";
const run = root + ".cache/f/runs/";
async function response(id) {
  const log = await readFile(run + id + "/output.log", "utf8");
  return JSON.parse(log.split("\n").find(line => line.startsWith('{"ok"')));
}
const server = await response("20261230T040752634Z-61938-0jyr3z");
const peer = await response("20261230T040746930Z-60818-j7q0su");
const test1 = Buffer.from(server.result.rows[0].base64, "base64");
const test2 = Buffer.from(peer.result.rows[0].base64, "base64");
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
assert.equal(sha(test1), "d45c9b888ee636de5f8fbac881d30ee0746a06994a5c87facf0f2ba5cc8a7e3d");
assert.equal(sha(test2), sha(test1));
const sourceReceipt = JSON.parse(await readFile(new URL("./🗑️generated/request-activation-g1-server.json", import.meta.url), "utf8"));
const sourceRow = sourceReceipt.result.rows.find(row => row.path.endsWith("🧵️request-activation/🟦️.ts"));
const fixtureRow = sourceReceipt.result.rows.find(row => row.path.endsWith("🧵️request-activation/🧪️tests/🔣️.json"));
const source = Buffer.from(sourceRow.base64, "base64");
const fixtureBytes = Buffer.from(fixtureRow.base64, "base64");
assert.equal(sha(source), "c11a4a3b9c27a58f2f95a967b8b266099794852372b9c14a80d96e1e24e534e0");
assert.equal(sha(fixtureBytes), "088e0e2d9fa3e51ea7bc1e7ff32869e276ca7fd8926a57334811906c5e8df0c9");
const js = stripTypeScriptTypes(source.toString("utf8"), {mode:"strip"}).replaceAll("export class ", "class ").replaceAll("export function ", "function ");
const activation = compileFunction(js + "\nreturn {SharedRequestActivation,InvocationCancellationScope,isCapturedRequest,trustCapturedRequest};")();
const cases = [];
class Database {
  constructor(name) { this.db = new DatabaseSync(name); }
  query(sql) { const statement = this.db.prepare(sql); return {get:(...args)=>statement.get(...args)}; }
  [Symbol.dispose]() { this.db.close(); }
}
function expect(value) {
  return {
    toBe: expected => assert.strictEqual(value, expected),
    toEqual: expected => assert.deepStrictEqual(value, expected),
    rejects: {
      toBeDefined: async () => { let threw=false; try { await value; } catch(error) { threw=true; assert.notStrictEqual(error, undefined); } assert.ok(threw, "expected rejection"); },
      toThrow: async expected => { let threw=false; try { await value; } catch(error) { threw=true; assert.ok(String(error).includes(expected)); } assert.ok(threw, "expected rejection"); }
    }
  };
}
const testBindings = {expect, test:(name, fn)=>cases.push([name,fn]), Database, fixture:JSON.parse(fixtureBytes), ...activation};
const test = test1.toString("utf8");
const imports = test.split("\n").slice(0,4);
assert.ok(imports[0].includes("bun:test") && imports[1].includes("bun:sqlite") && imports[2].includes("🔣️.json") && imports[3].includes("../🟦️.ts"));
const body = test.split("\n").slice(4).join("\n");
compileFunction(stripTypeScriptTypes(body,{mode:"strip"}), Object.keys(testBindings))(...Object.values(testBindings));
assert.equal(cases.length, 8);
for (const [name, fn] of cases) { await fn(); console.log("PASS " + name); }

console.log("8 authenticated test bodies passed in Node with Bun test/SQLite import shims; this is not a Bun run or integration/typecheck.");
