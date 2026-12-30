import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { makeSealedOfflineInventory } from "./offline-sealed-inventory.mjs";

const generated = new URL("./🗑️generated/", import.meta.url);
const site = fileURLToPath(new URL("out3", generated));
const json = async (name, base) => JSON.parse(await readFile(new URL(name, base), "utf8"));
const seal = await json("rel5-site-seal.json", generated);
const cores = await json("rel5-coreproof.json", generated);
const validate = new (createRequire(import.meta.url)("ajv"))().compile(await json("offline-sealed-inventory.schema.json", import.meta.url));

test("sealed out3 inventory binds exact component routes and all included hashes", async () => {
  const inventory = await makeSealedOfflineInventory(site, seal, cores);
  assert.ok(validate(inventory), JSON.stringify(validate.errors));
  assert.equal(inventory.assets.length, 173);
  assert.equal(inventory.coreRoutes.length, 3);
  assert.ok(inventory.assets.every(({ url }) => !url.includes("/_semio/") && !url.endsWith(".d.ts")));
  const oracle = fileURLToPath(new URL("./offline-sealed-inventory-oracle.py", import.meta.url));
  const run = spawnSync(process.env.PDF_ACCEPTANCE_PYTHON ?? "python3", [oracle, site], {
    input: JSON.stringify(inventory), encoding: "utf8",
  });
  assert.equal(run.status, 0, run.stderr);
  assert.equal(run.stdout.trim(), "173 3");
});

test("capture mismatch and unbound core identities are refused", async () => {
  await assert.rejects(makeSealedOfflineInventory(site, seal, { ...cores, captureSha256: "0".repeat(64) }), /matching static release seals/);
  const files = { ...cores.files }, first = Object.keys(files)[0];
  files[first] = { ...files[first], sha256: "0".repeat(64) };
  await assert.rejects(makeSealedOfflineInventory(site, seal, { ...cores, files }), /core proof and runtime inventory disagree/);
  const changed = { ...cores, componentSha256: "0".repeat(64) };
  await assert.rejects(makeSealedOfflineInventory(site, seal, changed), /receipt and component proof disagree/);
});
