/** 🏷️ Checks the Draw clipboard JSON and library save edges in an isolated Vite compilation. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { build } from "vite";
import {
  DRAW_VITE_WITNESS,
  DRAW_VITE_WITNESS_INPUTS,
  drawSourceWitnessPluginsV2,
} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️draw-source-witness/🟦️.ts";

const workspace = process.cwd();
const ticket = import.meta.dir;
const generated = join(ticket, "🗑️generated");
await mkdir(generated, { recursive: true });
const root = await mkdtemp(join(generated, "vl-"));
try {
  const localization = DRAW_VITE_WITNESS_INPUTS.find(path => path.endsWith("🧭️open-with/📋️clipboard-source.json"));
  assert(localization);
  const chooser = join(workspace, dirname(localization), "🟦️.tsx");
  const recoveryLabels = DRAW_VITE_WITNESS_INPUTS.find(path => path.endsWith("📚️DocumentLibrary/🧬️schema/🔣️.json"));
  assert(recoveryLabels);
  const names = DRAW_VITE_WITNESS_INPUTS.filter(path => path !== localization && path !== recoveryLabels).map(path => join(workspace, path));
  names.push(chooser);
  const aliases = Object.fromEntries(names.map((path, index) => ["@witness/" + index, path]));
  const files = DRAW_VITE_WITNESS_INPUTS.filter(path =>
    path.endsWith("🌐️browser-store/🟦️.ts") || path.endsWith("📚️DocumentLibrary/🟦️.tsx"))
    .map(path => join(dirname(path), "📄️files", "🟦️.ts").replaceAll("\\", "/"));
  assert.equal(files.length, 2);
  const library = DRAW_VITE_WITNESS_INPUTS.find(path => path.endsWith("📚️DocumentLibrary/🟦️.tsx"));
  assert(library);
  const saveState = join(dirname(library), "💾️save-state", "🟦️.tsx").replaceAll("\\", "/");
  const proven = [localization, recoveryLabels, saveState, ...files];
  const allowed = new Set([...names, ...proven.map(path => join(workspace, path))].map(path => resolve(path)));
  const entry = join(root, "entry.ts");
  const entryText = Object.keys(aliases).map((alias, index) => `import * as input${index} from ${JSON.stringify(alias)};`);
  entryText.push(`globalThis.checkDrawWitness = [${names.map((_, index) => "input" + index).join(", ")}];`);
  await writeFile(entry, entryText.join("\n"));
  await writeFile(join(root, "index.html"), '<script type="module" src="/entry.ts"></script>');
  const witness = drawSourceWitnessPluginsV2(workspace);
  const stub = "\0draw-witness-probe-stub";
  const isolate = {
    name: "draw-witness-probe-isolate",
    enforce: "pre",
    resolveId(id, importer, options) {
      if (!importer || !allowed.has(resolve(importer)) || id.startsWith("\0")) return null;
      const path = isAbsolute(id) ? resolve(id) : resolve(dirname(importer), id);
      return allowed.has(path) || path === entry ? null : stub + (options.attributes.type === "json" ? "-json" : "");
    },
    load(id) { return id.startsWith(stub) ? { code: "export default {};", syntheticNamedExports: true } : null; },
  };
  await build({
    root, configFile: false, logLevel: "warn", plugins: [witness.main, isolate], resolve: { alias: aliases },
    build: { outDir: "out", minify: false },
  });
  const manifest = JSON.parse(await readFile(join(root, "out", DRAW_VITE_WITNESS), "utf8"));
  for (const path of proven) {
    const body = await readFile(join(workspace, path));
    const digest = createHash("sha256").update(body).digest("hex");
    assert.deepEqual(manifest.inputs.find(row => row.path === path), { path, bytes: body.length, sha256: digest });
  }
  assert(DRAW_VITE_WITNESS_INPUTS.every(path => manifest.inputs.some(row => row.path === path)));
  const scripts = await Promise.all(manifest.outputs.filter(row => row.path.endsWith(".js"))
    .map(row => readFile(join(root, "out", row.path), "utf8")));
  for (const label of ["System clipboard", "Systemzwischenablage", "Saving drawing as a file…", "Zeichnung wird als Datei gespeichert …"]) assert(scripts.some(script => script.includes(label)));
  console.log("Vite recorded the exact Draw clipboard and recovery translations, the save state, and both library file adapters.");
} finally {
  await rm(root, { recursive: true, force: true });
}
