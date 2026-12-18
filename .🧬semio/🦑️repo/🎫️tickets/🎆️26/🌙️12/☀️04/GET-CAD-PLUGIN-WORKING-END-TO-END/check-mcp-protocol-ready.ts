import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { WARM_MCP_HANDSHAKE_ID, WarmMcpGateway } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🟦️.ts";
const root = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧪️tests";
const testSource = readFileSync(root + "/protocol-ready.test.ts", "utf8").split("\n").filter(line => !line.startsWith("import ")).join("\n");
const cases = JSON.parse(readFileSync(root + "/protocol-ready.json", "utf8"));
let passed = 0;
const test = (name: string, run: () => void) => {
  run();
  passed++;
  console.log(name);
};
const expect = (actual: unknown) => ({
  toBe: (wanted: unknown) => assert.equal(actual, wanted),
  toEqual: (wanted: unknown) => assert.deepEqual(actual, wanted),
  toHaveLength: (wanted: number) => assert.equal((actual as {length:number}).length, wanted),
});
const body = new Bun.Transpiler({loader:"ts"}).transformSync(testSource);
new Function("Database", "WARM_MCP_HANDSHAKE_ID", "WarmMcpGateway", "cases", "expect", "test", body)(Database, WARM_MCP_HANDSHAKE_ID, WarmMcpGateway, cases, expect, test);
assert.equal(passed, cases.length);
console.log(passed + " gateway protocol cases match SQLite");
