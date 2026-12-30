import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, resolve, sep } from "node:path";
import { build } from "vite";
import {
  DRAW_VITE_WITNESS,
  DRAW_VITE_WITNESS_INPUTS,
  drawSourceWitnessPluginsV2,
} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️draw-source-witness/🟦️.ts";

const root = process.cwd();
const out = resolve(Bun.argv[2]!);
const paths = [...new Set([...DRAW_VITE_WITNESS_INPUTS, ...Bun.argv.slice(3)])];
const aliases = Object.fromEntries(paths.map((path, index) => ["@draw-probe/" + index, join(root, path)]));
const exact = new Set(Object.values(aliases));
const probe = await mkdtemp(join(dirname(out), "vite-source-probe-"));
try {
  await writeFile(join(probe, "index.html"), '<script type="module" src="/entry.ts"></script>');
  const modules = Object.keys(aliases).map(alias => "import(" + JSON.stringify(alias) + ")");
  await writeFile(join(probe, "entry.ts"), "void Promise.all([" + modules.join(",") + "]).then(values => console.log(values));");
  await build({
    configFile: false, publicDir: false, root: probe, logLevel: "silent",
    resolve: { alias: aliases },
    plugins: [drawSourceWitnessPluginsV2(root).main as never],
    esbuild: { jsx: "automatic" },
    build: {
      outDir: out, emptyOutDir: false, minify: "esbuild", modulePreload: { polyfill: false },
      rollupOptions: {
        external: (id, importer) => {
          if (importer === undefined || id.startsWith("@draw-probe/") || id.startsWith("\0")) return false;
          const path = id.startsWith(".") ? resolve(dirname(importer), id) : isAbsolute(id) ? resolve(id) : id;
          return !exact.has(path) && !path.startsWith(probe + sep) && id !== "/entry.ts";
        },
      },
    },
  });
} finally { await rm(probe, { recursive: true, force: true }); }
const manifest = JSON.parse(await readFile(join(out, DRAW_VITE_WITNESS), "utf8"));
const sha = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
assert.deepEqual(new Set(manifest.inputs.map((row: { path: string }) => row.path)), new Set(paths));
for (const input of manifest.inputs) {
  const bytes = await readFile(join(root, input.path));
  assert.equal(input.bytes, bytes.length);
  assert.equal(input.sha256, sha(bytes));
}
for (const output of manifest.outputs) {
  const bytes = await readFile(join(out, output.path));
  assert.equal(output.bytes, bytes.length);
  assert.equal(output.sha256, sha(bytes));
}
assert(manifest.outputs.length >= exact.size);
console.log(JSON.stringify({ inputs: manifest.inputs, outputs: manifest.outputs, startup: manifest.startup, scope: "isolated entry compilation; other imports external" }));
