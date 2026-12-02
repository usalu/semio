import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(import.meta.dir, "../../../../../../..");
const wgpu = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu");
const refresh = process.argv.includes("--refresh-closure");
if (refresh || process.argv.includes("--check-closure")) {
  const { checkWgpuBrowserClosure, generateWgpuBrowserClosure } = await import(pathToFileURL(resolve(wgpu, "📽️projection/🔭️browser-closure/🟦️.ts")).href);
  if (refresh) console.log(JSON.stringify(await generateWgpuBrowserClosure(root)));
  await checkWgpuBrowserClosure(root);
}
const producerTarget = "@semio-tech/framework-renderer-wgpu:generate-frame-worker";
const { renderWgpuPackageArtifacts } = await import(pathToFileURL(resolve(wgpu, "📽️projection/🟦️.ts")).href);
const { nodes } = await renderWgpuPackageArtifacts(root, { producerTarget });
const committed = resolve(wgpu, "🎞️frame-worker/🤖️generated/🟨️.js");
const current = nodes.find(node => resolve(root, node.path) === committed);
if (!current) throw new Error("The WGPU package producer omitted the frame worker");
for (const marker of ["semioWgpuWorkerBootstrap", "duplicate-boot", "InteractiveWorkerScheduler"]) {
  if (!current.content.includes(marker)) throw new Error("The frame worker omitted " + marker);
}
const sha256 = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");
const output = new URL("./🗑️generated/fem-browser-frame-worker.js", import.meta.url);
await writeFile(output, current.content);
if (process.argv.includes("--refresh-worker")) {
  const { generateFrameWorker, checkFrameWorker } = await import(pathToFileURL(resolve(wgpu, "🎞️frame-worker/🏗️builder/🟦️.ts")).href);
  const bundleRoot = resolve(wgpu, "📦️packages/🟦️typescript");
  await generateFrameWorker(bundleRoot);
  await checkFrameWorker(bundleRoot);
}
console.log(JSON.stringify({ staged: sha256(current.content), committed: sha256(await readFile(committed)) }));
