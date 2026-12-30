import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { test } from "node:test";
import toml from "@iarna/toml";
import fixture from "./mounted-pack-boundary.json" with { type: "json" };

test("the extracted source and path dependencies form the declared boundary", () => {
  const root = resolve(import.meta.dirname, "../../../../../../..");
  const doc = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document");
  const source = readFileSync(resolve(doc, "📥️mounted-pack/🦀️.rs"));
  const manifestPath = resolve(doc, "📥️mounted-pack/📦️packages/🦀️rust/Cargo.toml");
  const manifest = toml.parse(readFileSync(manifestPath, "utf8"));
  assert.equal(source.length, fixture.extractedBytes);
  assert.ok(readFileSync(resolve(doc, "🦀️.rs"), "utf8").includes(fixture.newDeclaration));
  assert.ok(fixture.baselineBytes - source.length + Buffer.byteLength(fixture.newDeclaration) - Buffer.byteLength(fixture.oldDeclaration) <= fixture.limitBytes);
  for (const dependency of Object.values(manifest.dependencies)) assert.ok(existsSync(resolve(dirname(manifestPath), dependency.path, "Cargo.toml")));
});
