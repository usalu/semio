/** 🧵️ Builds and verifies the owned browser bundles without recompiling the renderer Wasm. */
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, resolve } from "node:path";
import { assertGeneratedSources, readSourceInputContract } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟨️.mjs";
import { renderBrowserBoot, checkBrowserBoot } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⚙️browser-build/🟦️.ts";
import { checkFrameWorker, generateFrameWorker } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🏗️builder/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../..");
const wgpu = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu");
const bundle = resolve(wgpu, "📦️packages/🟦️typescript");
assertGeneratedSources(readSourceInputContract(resolve(wgpu, "⚙️browser-build/🔣️.json")), root);
const proof: Record<string, string> = {};
const sha256 = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");
for (const [entry, route] of [["browser-boot", "/🚀️boot.js/🟨️.js"], ["renderer-boot", "/🎬️renderer-boot.js/🟨️.js"]] as const) {
  const artifact = await renderBrowserBoot(bundle, root, entry);
  mkdirSync(dirname(artifact.path), { recursive: true });
  writeFileSync(artifact.path, artifact.content);
  await checkBrowserBoot(bundle, root, entry);
  proof[route] = sha256(artifact.path);
}
await generateFrameWorker(bundle);
await checkFrameWorker(bundle);
proof["/🎞️frame-worker.js/🟨️.js"] = sha256(resolve(wgpu, "🎞️frame-worker/🤖️generated/🟨️.js"));
console.log(JSON.stringify(proof));
