import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ensurePreview2ShimVendorAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts";
import { shardWorkerSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import { SHARD_WORKER_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { MODULE_SHARD_DIRECTORY } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";

/** 📦️ Native `support` stage: vendor shims and shard worker into the prototype plugin-modules root, exactly what `SupportScript` publishes.
 * Usage: `bun native-stage-support.ts` from the workspace root.
 * @see ./native-stage-modules.ts */
const root = process.cwd(), modules = join(root, ".cache/b/p/m/browser/prototype/modules"), vendor = join(modules, PREVIEW2_VENDOR_RELATIVE);
mkdirSync(vendor, { recursive: true });
if (!existsSync(join(vendor, "🤝️bytecode-alliance"))) ensurePreview2ShimVendorAt(vendor, root);
mkdirSync(join(modules, MODULE_SHARD_DIRECTORY), { recursive: true });
writeFileSync(join(modules, MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), shardWorkerSource());
console.log("vendor shims and shard worker staged; the guestslim font asset comes from native-fonts.sh (served from the infinite fonts publication root)");
