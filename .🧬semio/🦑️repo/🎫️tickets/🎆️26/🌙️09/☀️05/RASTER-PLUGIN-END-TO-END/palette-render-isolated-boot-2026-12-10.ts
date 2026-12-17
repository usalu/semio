import { createHash } from "node:crypto";
import { mkdir } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu";
const load = (path: string) => import(pathToFileURL(resolve(root, path)).href);
const inventory = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟨️.mjs");
const api = await load(base + "/⚙️browser-build/🟦️.ts");
inventory.assertGeneratedSources(inventory.readSourceInputContract(resolve(root, base, "⚙️browser-build/🔣️.json")), root);
api.assertPinnedBunVersion();
const artifact = await api.renderBrowserBoot(resolve(root, base, "📦️packages/🦀️rust"), root, "browser-boot");
if (!artifact.content.includes("pendingEdit")) throw Error("Browser boot does not contain current mirror fix");
const output = resolve(import.meta.dir, "🗑️generated/palette-current-browser-boot.js");
await mkdir(dirname(output), { recursive: true });
await Bun.write(output, artifact.content);
const hash = createHash("sha256").update(artifact.content).digest("hex");
console.log(JSON.stringify({ output, declaredOutput: artifact.path, sha256: hash, bytes: Buffer.byteLength(artifact.content), pendingEdit: true, bun: Bun.version }));
