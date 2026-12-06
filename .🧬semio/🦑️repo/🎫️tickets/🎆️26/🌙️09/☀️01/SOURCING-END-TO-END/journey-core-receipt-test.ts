import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { coreReceipt } from "./journey-core-receipt.ts";

const cases = JSON.parse(await readFile(new URL("./journey-core-receipt-cases.json", import.meta.url), "utf8")) as { name: string; bodyHex: string; headerBytes: number; expectedBytes: number; expectedSha256: string; pass: boolean }[];
for (const item of cases) {
  const run = () => coreReceipt(Promise.resolve(Buffer.from(item.bodyHex, "hex")), item.headerBytes, { path: item.name, byteLength: item.expectedBytes, sha256: item.expectedSha256 });
  if (item.pass) assert.deepEqual(await run(), { path: item.name, bytes: item.expectedBytes, sha256: item.expectedSha256 });
  else await assert.rejects(run, undefined, item.name);
}
console.log(`Passed ${cases.length} core receipt cases`);
