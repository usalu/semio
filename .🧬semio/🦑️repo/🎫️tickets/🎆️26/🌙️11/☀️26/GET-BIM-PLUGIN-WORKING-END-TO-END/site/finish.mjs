/** 🎁️ Turns the production bundle into a folder a static host can serve: component cores as gzip payloads, no development script in the pages,
 * no pictures nothing refers to, the host files. usage: bun finish.mjs <copy of the snapshot> <bundle> <deploy folder> */
import { chmodSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { gzipSync } from "node:zlib";
import { pageScript } from "./page-start.js";
import { BUNDLES, TREES, kept, release, startup } from "./release.mjs";
import patterns from "./startup.json";
const [root, bundle, out] = process.argv.slice(2), hostLimit = 100_000_000;
const { browserCoreName, compressBrowserCore, gzipCoreLoader, gzipCoreSuffix } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts"));
const walk = folder => readdirSync(folder, { recursive: true }).map(String).filter(name => statSync(join(folder, name)).isFile());
/** 📂️ The files of this deployment, without the folders held for the one before. */
const made = () => walk(out).filter(name => !held.has(name.split("/")[0]));
/** 🕰️ The folders of the deployment before stay, so a page opened or cached before this one still finds its own files and never another's. */
const record = join(out, "release.json"), before = existsSync(record) ? JSON.parse(readFileSync(record, "utf8")) : null;
if (before) kept({ trees: [], large: {} }, before);
const held = new Set([".git", "CNAME", "README.md", "LICENSE", ...(before?.trees ?? []).map(tree => tree.slice(1, -1))]);
for (const name of existsSync(out) ? readdirSync(out) : []) if (!held.has(name)) { rmSync(join(out, name), { recursive: true, force: true }); }
mkdirSync(out, { recursive: true });
const raw = walk(bundle), cores = raw.filter(name => browserCoreName.test(name));
for (const name of raw) if (!cores.includes(name) && basename(name) !== ".semio-artifact.json") { mkdirSync(join(out, name, ".."), { recursive: true }); cpSync(join(bundle, name), join(out, name)); chmodSync(join(out, name), 0o644); }
for (const name of cores) await compressBrowserCore(join(bundle, name), join(out, name + gzipCoreSuffix));
for (const folder of new Set(cores.map(name => join(name, "..")))) {
  const names = cores.filter(name => join(name, "..") === folder).map(name => basename(name)), binding = join(out, folder, names[0].replace(/\.core\d*\.wasm$/u, ".js"));
  writeFileSync(binding, gzipCoreLoader(readFileSync(binding, "utf8"), names));
}
/** 🕶️ No path of the building machine reaches the site: the data folder gets a neutral name, any other one is an error. */
const home = process.env.HOME, personal = [];
for (const name of made().filter(name => /\.(?:js|css|html|json|map|svg|md|txt)$/u.test(name))) {
  const before = readFileSync(join(out, name), "utf8"), after = before.replaceAll(new RegExp(`${home}/\\.frz/[^"'\`\\s]*?/data[^"'\`\\s/]*`, "gu"), "/documents").replaceAll(join(root) + "/", "").replaceAll(home + "/Documents/semio/", "");
  if (after !== before) writeFileSync(join(out, name), after);
  if (after.includes(home)) personal.push(name + ": " + after.slice(after.indexOf(home), after.indexOf(home) + 90));
}
if (personal.length) throw new Error("Local paths in the site:\n" + personal.slice(0, 8).join("\n"));
const texts = made().filter(name => /\.(?:js|css|html|json|svg)$/u.test(name) && !name.startsWith("🖼️assets/🖼️images")).map(name => readFileSync(join(out, name), "utf8")).join("\n");
let dropped = 0;
for (const folder of ["🖼️assets/🖼️images", "🖼️assets/🌱️metabolism"]) for (const name of existsSync(join(out, folder)) ? walk(join(out, folder)) : []) {
  const file = basename(name);
  if ([file, encodeURI(file), JSON.stringify(file).slice(1, -1)].some(form => texts.includes(form)) && !/^🟦️|^🔣️\.json$/u.test(file)) continue;
  dropped += statSync(join(out, folder, name)).size; rmSync(join(out, folder, name));
}
/** 🔤️ A component without typst never reads the typesetting fonts, so it gets an empty-bodied font pack in place of 8.8 MB. */
const typesets = cores.some(name => readFileSync(join(bundle, name)).includes("typst")), fonts = join(out, "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin");
if (!typesets && existsSync(fonts)) { const pack = Buffer.alloc(20); pack.writeUInt32LE(1, 0); pack.writeUInt32LE(12, 4); writeFileSync(fonts, pack); console.log("[site] the component does not typeset: typst fonts left out"); }
/** 🏷️ Hashed folder names, then the pages that name them. */
const site = release(new Map(made().filter(name => [BUNDLES, ...TREES].includes(name.split("/")[0]) || (!name.includes("/") && name.endsWith(".html"))).map(name => [name, readFileSync(join(out, name))])));
for (const name of [BUNDLES, ...TREES]) if (!held.has(name)) rmSync(join(out, name), { recursive: true, force: true });
for (const [name, bytes] of site.files) { mkdirSync(join(out, name, ".."), { recursive: true }); writeFileSync(join(out, name), bytes); }
const first = startup(site.files, patterns, (bytes, name) => (name.endsWith(".bin") ? bytes.length : gzipSync(bytes, { level: 6 }).length));
for (const pattern of patterns) if (!startup(site.files, [pattern], () => 0).length) throw new Error(`No file of this site matches the start file ${pattern}`);
for (const page of readdirSync(out).filter(name => name.endsWith(".html"))) {
  const before = readFileSync(join(out, page), "utf8");
  let after = before.replace(/<script type="module">import \{ injectIntoGlobalHook \} from "\/@react-refresh";[\s\S]*?<\/script>\s*/u, "").replace("<title>semio · os</title>", "<title>semio · bim</title>");
  const entry = /<script type="module" crossorigin src="([^"]+)"><\/script>/u.exec(after);
  if (!entry) throw new Error(`${page} has no entry module`);
  after = after.replace(/\s*<link rel="modulepreload"[^>]*>/gu, "").replace(entry[0], () => pageScript(entry[1], first, site.trees));
  if (after.includes("@react-refresh")) throw new Error(`${page} still loads the development refresh`);
  writeFileSync(join(out, page), after);
}
/** 🗄️ The browser's own document store, with the hash function of the repository. */
const hashes = walk(join(root, "🧰️framework/🔨️modules")).find(name => name.endsWith(".ts") && !name.includes("🧪️tests") && /export (?:function|const) blake3Hex\b/u.test(readFileSync(join(root, "🧰️framework/🔨️modules", name), "utf8")));
const built = await Bun.build({ entrypoints: [join(import.meta.dir, "storage-worker.ts")], target: "browser", minify: true, format: "iife", define: { SEMIO_RELEASE: JSON.stringify(kept(site, before)) }, plugins: [{ name: "blake3", setup(build) { build.onResolve({ filter: /^semio:blake3$/u }, () => ({ path: join(root, "🧰️framework/🔨️modules", hashes) })); } }] });
if (!built.success) throw new Error(built.logs.join("\n"));
writeFileSync(join(out, "storage-worker.js"), await built.outputs[0].text());
writeFileSync(record, JSON.stringify({ trees: site.trees, large: site.large }) + "\n");
writeFileSync(join(out, ".nojekyll"), "");
const files = walk(out).filter(name => !name.startsWith(".git/")), sizes = files.map(name => statSync(join(out, name)).size), large = files.filter((_, index) => sizes[index] > hostLimit);
if (large.length) throw new Error(`Over the host's file limit: ${large.join(", ")}`);
console.log(`[site] first visit ${(first.reduce((sum, file) => sum + file.wire, 0) / 1e6).toFixed(1)} MB on the wire in ${first.length} files, folders ${site.trees.join(" ")}`);
console.log(`[site] ${files.length} files, ${(sizes.reduce((a, b) => a + b, 0) / 1e6).toFixed(1)} MB, largest ${(Math.max(...sizes) / 1e6).toFixed(1)} MB, unused pictures left out ${(dropped / 1e6).toFixed(1)} MB`);
