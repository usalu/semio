/** 🧰️ Confirms the fleet can run the exact installed release optimizer against a small lawful core. */
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const workspace = process.cwd();
const build = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization");
const fleet = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts");
const { pluginWasmOptToolV1 } = await import(join(build, "🪶️wasm-opt/🟦️.ts"));
const { offloadCommandV1 } = await import(fleet);
const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "fleet-wasm-"));
const input = join(folder, "input.wasm"), output = join(folder, "core.wasm");
const core = Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0);
await writeFile(input, core);
const tool = pluginWasmOptToolV1({ repoRoot: workspace }, core.length, "semio_hub_raster");
const digest = createHash("sha256").update(await readFile(tool.command)).digest("hex");
const result = await offloadCommandV1({
  tool: { name: "wasm-opt", digest },
  arguments: ["@root/in/core.wasm", ...tool.args, "-o", "@root/out/core.wasm"],
  inputs: new Map([["in/core.wasm", input]]), outputs: new Map([["out/core.wasm", output]]),
  root: folder, environment: { ...process.env, SEMIO_UNIT_CACHE_WORKSPACE_ROOT: workspace },
  label: "Raster release optimizer verification", key: null, seconds: 45, signal: AbortSignal.timeout(60000),
});
console.log(JSON.stringify({ kind: result.kind, reason: result.reason, detail: result.detail, toolDigest: digest }));
if (result.kind !== "done") process.exit(1);
if (!(await WebAssembly.validate(await readFile(output)))) throw Error("Fleet optimizer returned an invalid core");
