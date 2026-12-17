import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";

const root = resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory");
const { admitNativeDirectoryCapacityV1 } = await import(pathToFileURL(resolve(root, "🟦️.ts")).href);
const { default: fixture } = await import(pathToFileURL(resolve(root, "🧪️tests/🧫️fixtures/🔣️.json")).href);
const database = new Database(":memory:");
const accepted = database.query("SELECT ?2 <= ?3 AND ?1 + ?2 <= ?5 AND ?4 + ?2 <= ?5 AS allowed");

try {
  for (const { id, value, accepted: expected } of fixture.admission) {
    const { usedBytes, requestBytes, filesystemBytes, reservedBytes, maximumPhysicalBytes } = value;
    const oracle = accepted.get(usedBytes, requestBytes, filesystemBytes, reservedBytes, maximumPhysicalBytes) as { allowed: number };
    assert.equal(Boolean(oracle.allowed), expected, id);
    if (expected) admitNativeDirectoryCapacityV1(value);
    else assert.throws(() => admitNativeDirectoryCapacityV1(value), (error) => {
      assert.deepEqual((error as Error).cause, value, id);
      return true;
    });
  }
  console.log(`Matched ${fixture.admission.length} capacity vectors and their refusal details.`);
} finally {
  database.close();
}
