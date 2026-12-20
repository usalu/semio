import { join, resolve } from "node:path";
import { rewritePreview2ShimImports } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts";
import { rewriteJcoAsyncResultLiftingAt, rewriteJcoComponentFactoryAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧬️jco-module-rewrites/🟦️.ts";
import { ensurePreview2ShimVendorAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
import { hostShimSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import { writeFile } from "node:fs/promises";
import { writeFile } from "node:fs/promises";

const root = resolve(import.meta.dir, "../../../../../../../");
const staging = join(import.meta.dir, "🗑️generated", "browser-materialization");
const modulePath = join(staging, "module", "remodel.js");
const vendor = join(staging, "vendor");
ensurePreview2ShimVendorAt(vendor, root);
rewriteJcoAsyncResultLiftingAt(modulePath);
rewriteJcoComponentFactoryAt(modulePath);
rewritePreview2ShimImports(modulePath, vendor);
await writeFile(join(staging, "module", "🟨️.js"), hostShimSource());
