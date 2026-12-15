import { strict as assert } from "node:assert";
import { mkdtempSync, mkdirSync, chmodSync, lstatSync, rmSync } from "node:fs";
import { join } from "node:path";
import { sealJavascriptDependencyGenerationV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🔒️seal/🟦️.ts";

const base = mkdtempSync(join(import.meta.dir, "🗑️generated", "seal-anchor-"));
const generation = join(base, "generation");
try {
  mkdirSync(generation, { mode: 0o700 });
  chmodSync(generation, 0o700);
  const before = lstatSync(generation, { bigint: true });
  sealJavascriptDependencyGenerationV1(generation);
  const after = lstatSync(generation, { bigint: true });
  assert.equal(after.dev, before.dev);
  assert.equal(after.ino, before.ino);
  assert.equal(after.mode, before.mode & ~0o222n);
  assert.notEqual(after.mode, before.mode);
  console.log("Dependency seal narrows mode while preserving device and inode");
} finally {
  chmodSync(generation, 0o700);
  rmSync(base, { recursive: true });
}
