import assert from "node:assert/strict";
import { readExactEngineInventory } from "./verify-engine-inventory.ts";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { sourceCutProductsRootV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import { flowBrowserPackageRequestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/📋️contract/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🧬️schema/🔣️.json" with { type: "json" };

const [, , sourceDigest] = process.argv;
const mode = "prototype";
const products = sourceCutProductsRootV1(resolve(".cache/b/p/m"), { version: 1, sourceDigest });
const request = flowBrowserPackageRequestV1(products, { version: 1, mode });
const spec = schema.definitions.Protocol.const;
const required = [...spec.nativeFiles, spec.browser, spec.host, spec.declaration, "package.json"];
const files = readExactEngineInventory(request.path, request.owner, required, path => path.startsWith("snippets/"));
const family = JSON.parse(readFileSync(join(request.path, "package.json"), "utf8"));
assert.equal(family.semioWasmOwner.sourceOwner, spec.sourceOwner);
assert.equal(family.semioWasmOwner.mode, mode);
console.log(JSON.stringify({ sourceDigest, owner: request.owner, root: request.path, files }));
