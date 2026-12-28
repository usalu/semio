/** ✅️ Downloads a served release the way the boot page does (digests verified) and compiles every component core with the shipped loader. */
import { fileURLToPath, pathToFileURL } from "node:url";
import { resolve } from "node:path";

const [origin] = process.argv.slice(2);
if (!origin) throw Error("usage: verify.mjs <origin>");
const distribution = resolve(fileURLToPath(new URL(".", import.meta.url)), "../../../../../../../..", "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution");
const load = path => import(pathToFileURL(resolve(distribution, path)).href);
const { fillReleaseV1 } = await load("🪣️fill/🟨️.js"), { compilePublishedCoreModuleV1 } = await load("🗜️payload/🟦️.ts");
const release = await (await fetch(new URL("semio-release.json", origin))).json();
const entries = new Map();
const store = { match: async key => entries.get(key)?.clone(), put: async (key, value) => void entries.set(key, value) };
let shown = 0;
const { total } = await fillReleaseV1(release, { store, base: origin, progress: ({ done, total }) => { if (done - shown > total / 10 || done === total) { shown = done; console.log(`[verify] ${(done / 1e6).toFixed(1)} / ${(total / 1e6).toFixed(1)} MB`); } } });
for (const file of release.files.filter(file => file.path.endsWith(".wasm.gz.bin"))) {
  const url = new URL(file.path.split("/").map(encodeURIComponent).join("/"), origin).href;
  await compilePublishedCoreModuleV1(await fetch(url), url, undefined, bytes => bytes);
  console.log(`[verify] compiled ${file.path}`);
}
console.log(`[verify] ${release.files.length} files, ${total} bytes, all digests match`);
