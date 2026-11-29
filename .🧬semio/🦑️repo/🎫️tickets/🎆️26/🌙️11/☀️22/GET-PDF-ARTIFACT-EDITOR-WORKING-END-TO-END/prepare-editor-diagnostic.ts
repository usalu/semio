/** 🔬 Builds a private HTTP overlay for the PDF 1.7 editor and its native worker while the viewer components compile. */
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const root = process.cwd();
const generated = join(import.meta.dir, "🗑️generated");
const out = join(generated, process.env.PDF_EDITOR_DIAGNOSTIC_DIR ?? "isolated-editor");
const base = "semio_hub_stdio_pdf_1_7_editors_component";
const input = process.argv[2] ?? join(generated, "native-target/lane-w/t/wasm32-wasip2/prototype", base + ".wasm");
const pipeline = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization");
const vendor = "🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim";
const { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } = await import(join(pipeline, "🟦️.ts"));
await mkdir(out, { recursive: true });
const clean = join(out, "editor.wasm");
const stripped = Bun.spawnSync(["node", join(import.meta.dir, "strip-component-names.mjs"), input, clean], { stdout: "inherit", stderr: "inherit" });
if (stripped.exitCode !== 0) throw new Error("editor component stripping failed");
await transpilePluginComponentModulesAsync(clean, out, base, { repoRoot: root, mode: "prototype", environment: process.env, preview2VendorDir: join(root, ".cache/b/p/m/browser/prototype/modules", vendor) });
rewritePreview2ShimImports(join(out, base + ".js"), join(out, "..", vendor));
const { SHARD_WORKER_FILE } = await import(join(pipeline, "🧾️contract/🟦️.ts"));
const { shardWorkerSource } = await import(join(pipeline, "🧵️shard-worker-source/🟦️.ts"));
await writeFile(join(out, SHARD_WORKER_FILE), shardWorkerSource());
console.log("Private editor SHA-256", createHash("sha256").update(await readFile(clean)).digest("hex"));
