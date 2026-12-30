/** 🔗️ Turns the three raw engine components into the packages the recipe publishes, without compiling:
 * bun engine-postlink.ts <bundle tree> <raw wasm folder> <output folder> <wasm-bindgen> <wasm-opt>
 * Mirrors `wasm-pack build --target web --profile release --no-pack`, which reads the manifest's `custom` profile for wasm-opt. */
import { copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const [tree, raw, out, bindgen, opt] = process.argv.slice(2);
if (!tree || !raw || !out || !bindgen || !opt) throw new Error("usage: engine-postlink.ts <tree> <raw> <out> <wasm-bindgen> <wasm-opt>");
const { writeWasmPackageManifestV1 } = await import(pathToFileURL(join(tree, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/♻️reuse/🟦️.ts")).href);
const run = (command: string[]) => {
  const done = Bun.spawnSync(command, { stdout: "inherit", stderr: "inherit" });
  if (done.exitCode !== 0) throw new Error(`${command[0]} failed with ${done.exitCode}`);
};
const engines = [
  { module: "🧰️framework/🔨️modules/✍️editor", crate: "semio_framework_editor_component", base: "framework_editor", name: "@semio-tech/framework-editor-rs", folder: "901f7777ac37d0b41cc143fe" },
  { module: "🧰️framework/🔨️modules/🗺️surface", crate: "semio_framework_surface_component", base: "framework_surface", name: "@semio-tech/framework-surface-rs", folder: "c31d3002bfa916304f57c297" },
  { module: "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph", crate: "semio_os_node_graph_component", base: "framework_os_node_graph", name: "@semio-tech/framework-os-node-graph-rs", folder: "0eac234ec2c308c96333b196" },
];
const only = process.env.ENGINE_ONLY;
const selected = engines.filter(engine => process.env.ENGINE_SKIP !== engine.base && (only === undefined || only === engine.base));
if (selected.length === 0) throw new Error("No engine matches the requested package selection");
for (const engine of selected) {
  const input = join(raw, `${engine.crate}.wasm`), target = join(out, engine.folder), wasm = join(target, `${engine.base}_bg.wasm`);
  rmSync(target, { recursive: true, force: true });
  mkdirSync(target, { recursive: true });
  run([bindgen, input, "--out-dir", target, "--typescript", "--target", "web", "--out-name", engine.base]);
  const manifest = Bun.TOML.parse(readFileSync(join(tree, engine.module, "🧩️component/📦️packages/🦀️rust/Cargo.toml"), "utf8")) as { package: { metadata: { "wasm-pack": { profile: { custom: { "wasm-opt": false | string[] } } } } } };
  const flags = manifest.package.metadata["wasm-pack"].profile.custom["wasm-opt"];
  if (flags) {
    run([opt, wasm, "-o", `${wasm}.opt`, ...flags]);
    copyFileSync(`${wasm}.opt`, wasm);
    rmSync(`${wasm}.opt`);
  }
  const snippets = (readdirSync(target, { recursive: true }) as string[]).map((path) => path.replaceAll("\\", "/")).filter((path) => path.startsWith("snippets/") && statSync(join(target, path)).isFile()).sort();
  const files = [`${engine.base}_bg.wasm`, `${engine.base}.js`, `${engine.base}.d.ts`, `${engine.base}_bg.wasm.d.ts`];
  await writeWasmPackageManifestV1(target, { name: engine.name, files, main: files[1], module: files[1], types: files[2] }, { version: 1, sourceOwner: `${engine.module}/📦️packages/🦀️rust`, mode: "release" }, snippets);
  console.log(engine.base, "raw", statSync(input).size, "packaged", statSync(wasm).size, "wasm-opt", flags ? flags[0] : "off (manifest)", new Bun.CryptoHasher("sha256").update(readFileSync(wasm)).digest("hex"));
}
