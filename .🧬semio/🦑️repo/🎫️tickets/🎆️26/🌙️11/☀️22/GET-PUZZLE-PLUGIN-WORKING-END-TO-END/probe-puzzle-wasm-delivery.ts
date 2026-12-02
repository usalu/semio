/** 🪄️ Exercises the Puzzle engine catalog and the managed Vite resolver with a real generated package. */
import assert from "node:assert/strict";
import { readdir, stat } from "node:fs/promises";
import { resolve, join } from "node:path";
import { writeSync } from "node:fs";
import { build } from "vite";
import { frameworkOsEngineDeliveriesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { managedWasmPackagesVitePluginV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🕸️wasm/📦️delivery/🟦️.ts";

const [packageRoot, outputRoot] = process.argv.slice(2, 4).map(path => resolve(path));
assert(packageRoot && outputRoot);
const owner = frameworkOsEngineDeliveriesV1(outputRoot, { version: 1, mode: "prototype", facet: "play" }).find(row => row.id === "puzzle");
assert(owner);
const { packageName, files, entrypoint } = owner;
assert.equal(entrypoint, "generated");
const entry = join(packageRoot, "semio_puzzle.js");
for (const name of files) assert((await stat(join(packageRoot, name))).size > 0, name);
const plugin = managedWasmPackagesVitePluginV1([{ packageName, files, entrypoint, root: packageRoot, entry }]);
assert.equal(plugin.resolveId?.(packageName), entry);
assert.throws(() => plugin.resolveId?.(`${packageName}/undeclared`), /Declared managed WASM package file required/u);
const source = resolve("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🟦️.ts");
const stories = resolve("✏️s/🧑‍💻dev/🧩️puzzle/📖️stories");
const input = { board: source, ...(process.argv.includes("--stories") ? {
  "puzzle-2d": join(stories, "🎭️2d-fixtures", "🧪️.story.tsx"),
  "puzzle-3d": join(stories, "🎭️3d-world", "🧪️.story.tsx"),
  "puzzle-5d": join(stories, "🎭️5d-timeline", "🧪️.story.tsx"),
} : {}) };

try { await build({
  configFile: false,
  base: "./",
  define: { "import.meta.vitest": "undefined" },
  worker: { format: "es" },
  plugins: [plugin],
  build: {
    outDir: outputRoot,
    emptyOutDir: false,
    target: "esnext",
    minify: false,
    modulePreload: false,
    rollupOptions: {
      input,
      preserveEntrySignatures: "strict",
      output: { entryFileNames: "[name].mjs", chunkFileNames: "[name]-[hash].mjs" },
    },
  },
}); } catch (error) {
  writeSync(2, String(error) + "\n");
  process.exit(1);
}
const assets = await readdir(join(outputRoot, "assets"));
assert(assets.some(name => name.startsWith("semio_puzzle_bg-") && name.endsWith(".wasm")));
for (const name of Object.keys(input)) assert((await stat(join(outputRoot, name + ".mjs"))).size > 0, name);
writeSync(1, `The production Puzzle catalog and Vite resolver bundled ${Object.keys(input).join(", ")} with generated WASM\n`);
