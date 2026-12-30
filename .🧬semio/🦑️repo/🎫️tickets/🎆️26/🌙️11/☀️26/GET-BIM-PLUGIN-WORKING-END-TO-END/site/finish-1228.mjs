/** 🎁️ Turns the production bundle into a folder a static host can serve: component cores as gzip payloads, no development script in the pages,
 * all emitted assets and the host files. usage: bun finish.mjs <copy of the snapshot> <bundle> <deploy folder> */
import { createReadStream, lstatSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { dirname, join, posix, resolve, sep } from "node:path";
import { homedir } from "node:os";
import { gzipSync } from "node:zlib";
import { createHash } from "node:crypto";
import { pageScript } from "./page-start.js";
import { BUNDLES, TREES, kept, normalizeVite, readPinnedReleaseV1, release, startup } from "./release.mjs";
import patterns from "./startup-1228.json";
import { assertPackagePaths, packagedPaths, selectedFiles } from "./packaging.mjs";
import { writeCandidate } from "./compact-candidate.mjs";
import { oldRootPinsV1 } from "./upgrade-custody.mjs";
import { deriveHistoricalAliasesV1 } from "./historical-alias.mjs";
const [root, bundle, out, ...args] = process.argv.slice(2), hostLimit = 100_000_000;
if (!root || !bundle || !out) throw new Error("Usage: finish-1228.mjs ROOT BUNDLE OUTPUT [--previous RELEASE_JSON SHA256 ... --baseline BASELINE_JSON SHA256 --checkout CHECKOUT]");
const previous = [], historical = [], options = {};
for (let index = 0; index < args.length;) {
  const flag = args[index++];
  if (flag === "--previous") { if (!args[index] || !args[index+1]) throw Error("Invalid previous release"); previous.push([args[index++],args[index++]]); }
  else if (flag === "--baseline") { if (options.baseline || !args[index] || !args[index+1]) throw Error("Invalid baseline"); options.baseline=[args[index++],args[index++]]; }
  else if (flag === "--checkout") { if (options.checkout || !args[index]) throw Error("Invalid checkout"); options.checkout=args[index++]; }
  else throw Error("Unknown finisher option " + flag);
}
if (Boolean(options.baseline) !== Boolean(options.checkout) || Boolean(previous.length) !== Boolean(options.baseline && options.checkout)) throw Error("Previous cohorts require a pinned baseline and checkout");
const aliases = {};
if (previous.length) {
  const baselineBytes=readFileSync(options.baseline[0]);
  if (createHash("sha256").update(baselineBytes).digest("hex")!==options.baseline[1]) throw Error("Baseline digest differs");
  const baseline=JSON.parse(baselineBytes.toString("utf8")), checkout=realpathSync(options.checkout);
  if (realpathSync(baseline.root)!==checkout) throw Error("Baseline checkout differs");
  const pins=await Promise.all(["committed","current"].map(async cohort=>({cohort,roots:await oldRootPinsV1(baseline,cohort)})));
  if (!pins.every(row => previous.some(([,pin]) => pin === row.roots.get("release.json").sha256))) throw Error("Missing reviewed previous cohort");
  const currentRelease=readFileSync(join(checkout,"release.json"));
  if (createHash("sha256").update(currentRelease).digest("hex")!==pins[1].roots.get("release.json").sha256) throw Error("Current release changed");
  const used=new Set();
  for (const [file,pin] of previous) {
    const bytes=readFileSync(file), match=pins.filter(row=>row.roots.get("release.json").sha256===pin && !used.has(row.cohort));
    if (!match.length) throw Error("Previous release not bound to a reviewed cohort");
    const old=readPinnedReleaseV1(bytes,pin,true);
    for (const {cohort} of match) { used.add(cohort);
    const readAsset=async path=>{let current=checkout; for (const [i,part] of path.split("/").entries()) { current=join(current,part); const st=lstatSync(current); if(st.isSymbolicLink() || (i===path.split("/").length-1 ? !st.isFile() : !st.isDirectory())) throw Error("Invalid historical asset path"); } return readFileSync(current); };
    const derived=await deriveHistoricalAliasesV1({baselineBytes,baselineSha256:options.baseline[1],releaseBytes:bytes,releaseSha256:pin,cohort,readAsset});
    for (const [prefix,full] of Object.entries(derived.aliases)) { if (aliases[full] && aliases[full]!==prefix || Object.entries(aliases).some(([k,v])=>v===prefix && k!==full)) throw Error("Conflicting historical aliases"); aliases[full]=prefix; }
    historical.push({trees:old.trees,large:derived.paths});
    }
  }
}
kept({ trees: [], large: {} }, ...historical);
const generated = resolve(import.meta.dir, "..", "🗑️generated"), output = resolve(out);
if (dirname(output) !== generated || realpathSync(dirname(output)) !== realpathSync(generated)) throw new Error("Output must be an immediate child of the ticket generated folder");
try { lstatSync(output); throw new Error("Output must be fresh"); } catch (error) { if (error.code !== "ENOENT") throw error; }
const { browserCoreName, compressBrowserCore, gzipCoreLoader, gzipCoreSuffix } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts"));
const walk = folder => readdirSync(folder, { recursive: true }).map(name => String(name).split(sep).join("/")).filter(name => statSync(join(folder, name)).isFile());
const raw = selectedFiles(walk(bundle)), rules = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📏️rules/🔣️.json"), "utf8")), pathLimit = rules.maximumPathUnits;
if (!Number.isSafeInteger(pathLimit) || pathLimit < 1 || pathLimit > 256) throw new Error("Invalid repository path limit");
const proposed = packagedPaths(raw, { corePattern: browserCoreName, coreSuffix: gzipCoreSuffix });
const checkPaths = (names, target) => { assertPackagePaths(names, target, pathLimit); assertPackagePaths(names.map(name => name.normalize("NFD")), target.normalize("NFD"), pathLimit); };
checkPaths(raw, resolve(bundle));
if (process.env.SEMIO_PAGES_CHECKOUT) {
  const destination = resolve(process.env.SEMIO_PAGES_CHECKOUT);
  for (const target of [destination, destination + ".publishing/new", destination + ".publishing/old"]) checkPaths(proposed, target);
}
const scratch = mkdtempSync(join(generated, "fp-")), controller = new AbortController(); let serial = 0;
const stop = () => controller.abort(new Error("Packaging cancelled")); process.once("SIGINT", stop); process.once("SIGTERM", stop);
const temporary = bytes => { const name = join(scratch, "o" + serial++); if (bytes !== undefined) writeFileSync(name, bytes); return name; };
async function contains(path, needle) {
  let tail = Buffer.alloc(0);
  for await (const chunk of createReadStream(path, { signal: controller.signal })) {
    const data = Buffer.concat([tail, chunk]); if (data.includes(needle)) return true;
    tail = data.subarray(Math.max(0, data.length - needle.length + 1));
  }
  return false;
}
try {
const stage = new Map(), vite = raw.some(name => name.startsWith("assets/")), cores = raw.filter(name => browserCoreName.test(name));
for (const [index, name] of raw.entries()) {
  controller.signal.throwIfAborted(); if (index % 100 === 0) console.log("[site] reading " + index + " of " + raw.length + " files");
  const source = resolve(bundle, name);
  if (cores.includes(name)) { const compressed = temporary(); await compressBrowserCore(source, compressed, controller.signal); stage.set(name + gzipCoreSuffix, { bytes: await readFile(compressed, { signal: controller.signal }), source: compressed }); }
  else stage.set(name, { bytes: await readFile(source, { signal: controller.signal }), source });
}
const put = (name, bytes) => stage.set(name, { bytes: Buffer.from(bytes) });
for (const folder of new Set(cores.map(name => posix.dirname(name)))) {
  const names = cores.filter(name => posix.dirname(name) === folder).map(name => posix.basename(name));
  const binding = posix.join(folder, names[0].replace(/\.core\d*\.wasm$/u, ".js")), file = stage.get(binding);
  if (!file) throw new Error("Missing component binding " + binding);
  put(binding, gzipCoreLoader(file.bytes.toString("utf8"), names));
}
/** 🕶️ No path of the building machine reaches the site: the data folder gets a neutral name, any other one is an error. */
const home = homedir(), personal = [], homePattern = home.replace(/[.*+?^${}()|[\]\\]/gu, character => "\\" + character);
for (const [name, entry] of stage) if ( /\.(?:js|css|html|json|map|svg|md|txt)$/u.test(name)) {
  const before = entry.bytes.toString("utf8"), after = before.replaceAll(new RegExp(`${homePattern}/\\.frz/[^"'\`\\s]*?/data[^"'\`\\s/]*`, "gu"), "/documents").replaceAll(join(root) + "/", "").replaceAll(home + "/Documents/semio/", "");
  const protectedEvidence = name.startsWith("🔌️plugin-modules/") && ["🧾️receipt.json", "🧾️sources.json", "🧾️transpile.json", "🔣️.json"].includes(posix.basename(name));
  if (protectedEvidence) {
    if (after !== before || [home, root].some(path => before.includes(path) || before.includes(JSON.stringify(path).slice(1, -1)))) personal.push(name);
  } else {
    if (after !== before) put(name, after);
    if (after.includes(home)) personal.push(name + ": " + after.slice(after.indexOf(home), after.indexOf(home) + 90));
  }
}
if (personal.length) throw new Error("Local paths in the site:\n" + personal.slice(0, 8).join("\n"));
/** 🔤️ A component without typst never reads the typesetting fonts, so it gets an empty-bodied font pack in place of 8.8 MB. */
let typesets = false;
for (const name of cores) if (await contains(resolve(bundle, name), Buffer.from("typst"))) { typesets = true; break; }
const fonts = "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin";
if (!typesets && stage.has(fonts)) { const pack = Buffer.alloc(20); pack.writeUInt32LE(1, 0); pack.writeUInt32LE(12, 4); put(fonts, pack); console.log("[site] the component does not typeset: typst fonts left out"); }
const included = name => [BUNDLES, ...TREES, "assets"].includes(name.split("/")[0]) || (!name.includes("/") && name.endsWith(".html"));
if (vite) for (const [name, entry] of stage) {
  const normalized = included(name) && /\.(?:js|mjs|css|html)$/u.test(name);
  if (!normalized && /\.(?:js|mjs|css|html|json|map|svg|md|txt|webmanifest)$/u.test(name) && /(?:["'\x60(=])(?:\.\.?\/)*\/?assets\//u.test(entry.bytes.toString("utf8"))) throw new Error("Unrecognized Vite asset reference outside the normalizer: " + name);
}
const ownedBuffers = { reuseBuffers: true };
const publicFiles = new Map([...stage].filter(([name]) => included(name)).map(([name, entry]) => [name, entry.bytes]));
const site = release(normalizeVite(publicFiles, ownedBuffers), ownedBuffers);
const required = vite ? patterns.filter(pattern => !pattern.startsWith(BUNDLES + ".*/")) : [...patterns];
if (vite) {
  const html = site.files.get("index.html")?.toString("utf8") ?? "", entry = /<script type="module" crossorigin src="([^"]+)"><\/script>/u.exec(html)?.[1];
  if (!entry) throw new Error("Vite page has no entry module");
  const links = [...html.matchAll(/<link\b(?=[^>]*\brel="stylesheet")(?=[^>]*\bhref="([^"]+)")[^>]*>/gu)].map(match => match[1]);
  for (const reference of [entry, ...links]) {
    const url = new URL(reference, "https://site.invalid/");
    if (url.origin !== "https://site.invalid") throw new Error("External Vite startup asset");
    const name = decodeURIComponent(url.pathname).slice(1);
    if (!site.files.has(name)) throw new Error("Missing Vite startup asset " + name);
    required.push(name);
  }
}
const first = startup(site.files, required, (bytes, name) => (name.endsWith(".bin") ? bytes.length : gzipSync(bytes, { level: 6 }).length));
for (const pattern of required) if (!startup(site.files, [pattern], () => 0).length) throw new Error(`No file of this site matches the start file ${pattern}`);
for (const [page, bytes] of site.files) if (!page.includes("/") && page.endsWith(".html")) {
  const before = bytes.toString("utf8");
  let after = before.replace(/<script type="module">import \{ injectIntoGlobalHook \} from "\/@react-refresh";[\s\S]*?<\/script>\s*/u, "").replace("<title>semio · os</title>", "<title>semio · bim</title>");
  const entry = /<script type="module" crossorigin src="([^"]+)"><\/script>/u.exec(after);
  if (!entry) throw new Error(`${page} has no entry module`);
  after = after.replace(/\s*<link rel="modulepreload"[^>]*>/gu, "").replace(entry[0], () => pageScript(entry[1], first, site.trees));
  if (after.includes("@react-refresh")) throw new Error(`${page} still loads the development refresh`);
  site.files.set(page, Buffer.from(after));
}
/** 🗄️ The browser's own document store, with the hash function of the repository. */
/** 🌳️ Source files only: the dependency links of the copy point back into it. */
const sources = folder => readdirSync(folder, { withFileTypes: true }).flatMap(entry => (entry.name === "node_modules" ? [] : entry.isDirectory() ? sources(join(folder, entry.name)).map(name => join(entry.name, name)) : [entry.name]));
const hashes = sources(join(root, "🧰️framework/🔨️modules")).find(name => name.endsWith(".ts") && !name.includes("🧪️tests") && /export (?:function|const) blake3Hex\b/u.test(readFileSync(join(root, "🧰️framework/🔨️modules", name), "utf8")));
const built = await Bun.build({ entrypoints: [join(import.meta.dir, "storage-worker.ts")], target: "browser", minify: true, format: "iife", define: { SEMIO_RELEASE: JSON.stringify({ ...kept(site, ...historical), aliases }) }, plugins: [{ name: "blake3", setup(build) { build.onResolve({ filter: /^semio:blake3$/u }, () => ({ path: join(root, "🧰️framework/🔨️modules", hashes) })); } }] });
if (!built.success) throw new Error(built.logs.join("\n"));
const outputs = new Map([...stage].filter(([name]) => !included(name)).map(([name, entry]) => [name, entry]));
const originalName = name => {
  for (const tree of site.trees) {
    const prefix = tree.slice(1);
    if (!name.startsWith(prefix)) continue;
    const base = tree.slice(1, -18), from = vite && base === BUNDLES ? "assets" : base;
    return from + "/" + name.slice(prefix.length);
  }
  return name;
};
for (const [name, bytes] of site.files) {
  const original = stage.get(originalName(name));
  outputs.set(name, original?.source && original.bytes.equals(bytes) ? original : { bytes });
}
outputs.set("storage-worker.js", { bytes: Buffer.from(await built.outputs[0].arrayBuffer()) });
outputs.set("release.json", { bytes: Buffer.from(JSON.stringify({ trees: site.trees, large: site.large }) + "\n") });
outputs.set(".nojekyll", { bytes: Buffer.alloc(0) });
const paths = [...outputs.keys()];
if (process.env.SEMIO_PAGES_CHECKOUT) {
  const destination = resolve(process.env.SEMIO_PAGES_CHECKOUT);
  for (const target of [destination, destination + ".publishing/new", destination + ".publishing/old"]) checkPaths(paths, target);
}
let total = 0, largest = 0;
for (const [name, entry] of outputs) { total += entry.bytes.length; largest = Math.max(largest, entry.bytes.length); if (entry.bytes.length > hostLimit) throw new Error("Over the host file limit: " + name); }
if (total > rules.maximumTotalBytes) throw new Error("Over the host total size limit");
const entries = [...outputs].map(([path, entry]) => ({ path, source: entry.source ?? entry.bytes, expectedBytes: entry.bytes.length, expectedSha256: createHash("sha256").update(entry.bytes).digest("hex") }));
let last = -1;
const sealed = await writeCandidate(output, entries, { maxPathUnits: pathLimit, signal: controller.signal, onProgress: event => { if (event.files !== last && event.files % 100 === 0) { last = event.files; console.log("[site] compact " + event.files + " files"); } } });
console.log("[site] first visit " + (first.reduce((sum, file) => sum + file.wire, 0) / 1e6).toFixed(1) + " MB on the wire in " + first.length + " files, folders " + site.trees.join(" "));
console.log("[site] " + paths.length + " files, " + (total / 1e6).toFixed(1) + " MB, largest " + (largest / 1e6).toFixed(1) + " MB, compact manifest " + sealed.manifestSha256);
} finally { process.off("SIGINT", stop); process.off("SIGTERM", stop); rmSync(scratch, { recursive: true, force: true }); }
