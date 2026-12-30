import assert from "node:assert/strict";
import { readExactEngineInventory } from "./verify-engine-inventory.ts";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { sourceCutProductsRootV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import { frameworkOsEngineDeliveriesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";

const sourceDigest = process.argv[2], mode = "prototype";
const products = sourceCutProductsRootV1(resolve(".cache/b/p/m"), { version: 1, sourceDigest });
const deliveries = frameworkOsEngineDeliveriesV1(products, { version: 1, mode, facet: "renderer" });
for (const { id, root, files, request, sourceOwner, packageName } of deliveries) {
  const marker = join(root, ".semio-artifact.json");
  if (!existsSync(marker)) {
    console.log(JSON.stringify({ id, root, published: false }));
    continue;
  }
  const bytes = readExactEngineInventory(root, request.owner, [...files, "package.json"], path => path === ".gitignore" || path.startsWith("snippets/"));
  const family = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  assert.equal(family.semioWasmOwner.sourceOwner, sourceOwner);
  assert.equal(family.semioWasmOwner.mode, mode);
  assert.equal(family.name, packageName);
  console.log(JSON.stringify({ id, packageName, root, published: true, files: bytes }));
}
