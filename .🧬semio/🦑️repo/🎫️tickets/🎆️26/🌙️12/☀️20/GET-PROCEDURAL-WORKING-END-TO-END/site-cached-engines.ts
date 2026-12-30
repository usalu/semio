/** 🧊️ Lays the four browser engines held in the repo input cache out as one engine products folder, so the shell can be bundled before the capture's own engines are compiled: `bun site-cached-engines.ts <folder>`. */
import { copyFileSync, existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { frameworkOsEngineDeliveriesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { flowBrowserPackageRequestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/📋️contract/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../.."), target = resolve(process.argv[2]!), inputs = join(root, ".cache/f/inputs");
const held = new Map(readdirSync(inputs).flatMap((entry) => readdirSync(join(inputs, entry, "files")).map((name) => [name, join(inputs, entry, "files", name)] as const)));
const put = (from: string, to: string) => (mkdirSync(dirname(to), { recursive: true }), rmSync(to, { force: true }), copyFileSync(from, to));
const lay = (folder: string, files: readonly string[]) => {
  for (const name of files) put(held.get(name) ?? (() => { throw new Error(`Engine file not cached: ${name}`); })(), join(folder, name));
  writeFileSync(join(folder, ".semio-artifact.json"), "{}\n");
};
for (const row of frameworkOsEngineDeliveriesV1(target, { version: 1, mode: "prototype", facet: "renderer" })) lay(row.root, row.files);
const flow = flowBrowserPackageRequestV1(target, { version: 1, mode: "prototype" }).path, host = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm";
/** 🩹️ A flow runtime file of the patched overlay (`SITE_FLOW_OVERLAY`) where the series touches it, else of the sealed source (`SITE_FLOW_SOURCE`), else of the checkout. */
const runtime = (path: string) => [process.env.SITE_FLOW_OVERLAY, process.env.SITE_FLOW_SOURCE, root].flatMap((tree) => (tree ? [join(tree, host, path)] : [])).find((file) => existsSync(file))!;
lay(flow, ["flow_core_bg.wasm", "flow_core.js", "flow_core.d.ts", "flow_core_bg.wasm.d.ts"]);
put(runtime("🌐️browser/🏃️runtime/🟨️.js"), join(flow, "🌐️browser/🟨️.js"));
put(runtime("🖥️host/🏃️runtime/🟨️.js"), join(flow, "🖥️host/🟨️.js"));
put(runtime("🌐️browser/🏃️runtime/🟨️.d.ts"), join(flow, "🌐️browser/🟦️.d.ts"));
put(runtime("🖥️host/🏃️runtime/🟨️.js"), join(flow, "../🖥️host/🏃️runtime/🟨️.js"));
console.log(target);
