/** 🔬️ Attributes the validator with the archive’s static and dynamic import forms in a minimal Vite build. */
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { build } from "vite";

const root = resolve(process.argv[2]);
const staffage = resolve("🎓️teaching/🏛️architecture/🧍️staffage");
const library = resolve(staffage, "📦️packages/🟦️typescript/🟦️.ts");
const schema = resolve(staffage, "🧬️schema/🟦️.ts");
const owner = resolve(staffage, "🔨️modules/🗂️catalog/🟦️.ts");
const cast = resolve(staffage, "🌐️site/🏗️builder/🌐️vite/🌐️cast-stub.ts");
const entry = resolve(root, "entry.ts");
const facade = resolve(root, "validator.ts");
await mkdir(root, { recursive: true });

for (const [label, eager, deferred, pureLibrary] of [
  ["wide eager and wide deferred", library, library],
  ["wide eager and narrow deferred", library, owner],
  ["narrow eager and wide deferred", schema, library],
  ["narrow eager and narrow deferred", schema, owner],
  ["wide eager and wide deferred with pure barrel", library, library, true],
]) {
  await writeFile(entry, `export { CATEGORIES } from ${JSON.stringify(eager)};\nexport const load = () => import("./validator.ts");\n`);
  await writeFile(facade, `export { validateAsset, validateManifest } from ${JSON.stringify(deferred)};\n`);
  const { output } = await build({
    root,
    configFile: false,
    logLevel: "silent",
    cacheDir: resolve(root, "vite"),
    plugins: [{ name: "browser-cast-contract", enforce: "pre", resolveId: source => source.replaceAll("\\", "/").endsWith("📤️export/🎭️cast/🟦️.ts") ? cast : null }],
    build: {
      write: false,
      minify: false,
      rollupOptions: {
        input: entry,
        preserveEntrySignatures: "strict",
        treeshake: { moduleSideEffects: id => !(pureLibrary && id === library) && !/\/(?:🧊volume|📤export\/(?:🧊glb|🎬fbx|🗿model|🗜zip\/📦models)|🧊3d\/🗿model)\//u.test(id.replaceAll("\\", "/").replaceAll("\uFE0F", "")) },
      },
    },
  });
  const entryChunk = output.find(part => part.type === "chunk" && part.isEntry);
  const chunksWithValidator = output.filter(part => part.type === "chunk" && (part.modules[owner]?.renderedLength ?? 0) > 0);
  const validatorInEntry = chunksWithValidator.includes(entryChunk);
  const validatorInDeferredChunk = chunksWithValidator.some(part => part.isDynamicEntry);
  assert.equal(validatorInEntry, eager === library && !pureLibrary, label);
  assert.equal(validatorInDeferredChunk, !validatorInEntry, label);
  console.log(JSON.stringify({ label, entryBytes: Buffer.byteLength(entryChunk.code), validatorInEntry, validatorInDeferredChunk }));
}
