import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, readdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { createQualificationReceipt, publishQualificationReceipt } from "./cad-qualification-receipt.mjs";
import schema from "./cad-qualification.schema.json" with {type: "json"};
import fixture from "./fixtures/cad-qualification-cases.json" with {type: "json"};

const gates = schema.properties.gates.const;
const pins = {release:"0123456789ab", coreSha256:"a".repeat(64), indexSha256:"b".repeat(64),
  manifestSha256:"c".repeat(64), packedReceiptSha256:"d".repeat(64), nativeRosterSha256:"e".repeat(64)};
for (const row of fixture.filter(row => !row.promotionOnly && !row.mutatePacked && row.version === undefined)) {
  test(row.name, () => {
    const results = gates.map(name => ({name, exit:0}));
    if (row.dropLast) results.pop();
    if (row.dropGate) {
      const index = results.findIndex(({name}) => name === row.dropGate);
      assert.notEqual(index, -1, "The receipt must declare the camera stability gate");
      results.splice(index, 1);
    }
    if (row.duplicateLast) results.at(-1).name = results.at(-2).name;
    if (row.replaceLast) results.at(-1).name = row.replaceLast;
    if (row.failedGate) results[row.failedGate].exit = 1;
    const {nativeRosterSha256: _, ...withoutRoster} = pins;
    const run = () => createQualificationReceipt(row.noNativeRoster ? withoutRoster : pins, results, row.production ?? true, row.postVerified ?? true);
    if (!row.accepted) return assert.throws(run);
    assert.deepEqual(run(), {version:schema.properties.version.const, host:"cad.semio-tech.com", ...pins, gates});
  });
}

test("an existing successful receipt cannot be replaced", async () => {
  const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
  await mkdir(generated, {recursive: true});
  const scratch = await mkdtemp(join(generated, "cad-q-"));
  const file = join(scratch, "q.json");
  try {
    const results = gates.map(name => ({name, exit:0}));
    const receipt = createQualificationReceipt(pins, results, true, true);
    await publishQualificationReceipt(file, receipt);
    await assert.rejects(publishQualificationReceipt(file, {...receipt, release:"0123456789ac"}), {code:"EEXIST"});
    assert.deepEqual(JSON.parse(await readFile(file, "utf8")), receipt);
    assert.deepEqual(await readdir(scratch), ["q.json"]);
  } finally {
    await rm(scratch, {recursive: true});
  }
});
