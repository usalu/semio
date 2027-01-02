import { readFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { build } from "./natural-reference-ui-stage";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustEmbeddedCeilingV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { effectiveCargoSourceBoundaryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with { type: "json" };

const root = resolve(".");
const overlay = new Map([...build()].map(([path, file]) => [resolve(path), Buffer.from(file.before)]));
const manifests = ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/📦️packages/🦀️rust/Cargo.toml", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/📦️packages/🦀️rust/Cargo.toml", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/📦️packages/🦀️rust/Cargo.toml", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/📦️packages/🦀️rust/Cargo.toml"];
const cfg = ["target_arch=aarch64", "target_os=macos", "target_family=unix", "target_vendor=apple", "unix", "target_pointer_width=64", "test", "debug_assertions", "target_endian=little", "panic=abort", ...["8", "16", "32", "64", "ptr"].map(size => "target_has_atomic=" + size)];
const analysis = createRustSourceAnalysisV1();
const rows = [];
for (const path of manifests) {
  const manifestPath = resolve(root, path), directory = dirname(manifestPath);
  const manifest = Bun.TOML.parse(await readFile(manifestPath, "utf8")) as any;
  const features = new Set<string>(), pending = manifest.features?.default ? ["default"] : [];
  while (pending.length) { const feature = pending.pop()!; if (features.has(feature) || !manifest.features?.[feature]) continue; features.add(feature); pending.push(...manifest.features[feature].filter((value: string) => !value.includes("/") && !value.includes(":"))); }
  const inputs = await readRustSourceClosureV1([resolve(directory, manifest.lib.path)], root, [...cfg, ...[...features].map(feature => "feature=" + feature)], async path => {
    const staged = overlay.get(resolve(path)); if (staged) return staged;
    try { return await readFile(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
  }, { manifestDirectory: directory, generated() {}, compilerGenerated() {} }, analysis, false);
  if (manifest.package.name === "semio-renderer-wgpu-program-bridge") console.log(JSON.stringify(inputs.map(x => ({path:x.path, bytes:x.bytes, active:x.activeBytes, lines:x.activeLines}))));
  const counts = rustSourceCountsV1(inputs);
  const maximum = effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as Parameters<typeof effectiveCargoSourceBoundaryV1>[0], manifest.package.metadata?.semio?.["rust-source-boundary"], { manifest: relative(root, manifestPath).split("\\").join("/"), packageName: manifest.package.name, target: manifest.lib.name ?? manifest.package.name.replaceAll("-", "_"), kind: "lib" });
  const exceeded = counts.bytes > maximum.maxSourceBytes || counts.files > maximum.maxSourceFiles || counts.lines > maximum.maxActiveLines || counts.embedded.bytes > rustEmbeddedCeilingV1.bytes || counts.embedded.files > rustEmbeddedCeilingV1.files;
  rows.push({ name: manifest.package.name, counts, maximum, exceeded });
}
console.log(JSON.stringify(rows, null, 2));
if (rows.some(row => row.exceeded)) process.exitCode = 1;
