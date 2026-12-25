/** 🌐️ Prepares the inputs of the static CAD site and assembles the built bundle into the folder GitHub Pages serves. Called by publish-site.sh. */
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";

const LIVE = process.env.BOOT_LIVE_ROOT!, STAGE = process.env.SITE_STAGE!, SESSION = process.env.SITE_SESSION!, TARGET = process.env.SITE_TARGET!;
const PLUGIN = join(LIVE, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const products = join(LIVE, ".cache/b/p/m"), INSTANCE = join(products, "browser/prototype/instances/boot-live/cad");
const MODULES = join(INSTANCE, "modules"), EXTENSIONS = join(INSTANCE, "extensions"), CATALOG = join(LIVE, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const KEPT = new Set([".git", "CNAME", "README.md", ".nojekyll"]);
const files = (root: string, prefix = ""): string[] => readdirSync(join(root, prefix), { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? files(root, join(prefix, entry.name)) : [join(prefix, entry.name)]);
const built = () => readdirSync(MODULES).filter(name => existsSync(join(MODULES, name, "🌉️bridge.js")));

/** 🎮️ Writes the playground session with only the components that have a built module, so the page never asks for a missing one. */
function session(): void {
  const rows = JSON.parse(readFileSync(join(CATALOG, "🔌️plugins.json"), "utf8")) as any[];
  const present = rows.filter(row => built().includes(row.directoryName) && (row.pluginId === "cad" || row.extends === "cad"));
  if (!present.some(row => row.pluginId === "cad")) throw Error("The catalog or the module root has no cad component; run boot-live.sh modules cad and catalog");
  const plugins = present.map(row => ({ pluginId: row.pluginId, moduleUrl: `/${row.role === "extension" ? "🧩️extension-modules" : "🔌️plugin-modules"}/${row.directoryName}/🌉️bridge.js`, contributes: row.contributes, consumes: row.consumes, activationEvents: row.activationEvents, dependencies: row.dependsOn.map((pluginId: string) => ({ pluginId })) }));
  mkdirSync(SESSION, { recursive: true });
  writeFileSync(join(SESSION, "session.ts"), `export const PLAYGROUND_SESSION = ${JSON.stringify({ variant: "cad", registryPluginId: "cad", defaultAppId: "s.cad.cad@1/*#editor", hostMode: false, plugins }, null, 1)};\n`);
  writeFileSync(join(SESSION, "plugins.json"), JSON.stringify(rows));
  writeFileSync(join(SESSION, "playgrounds.json"), readFileSync(join(CATALOG, "🎠️playgrounds.json")));
  console.log("session: " + plugins.map(row => row.pluginId).join(", "));
}

/** 📦️ Copies the component modules, the shard worker and the shims beside the bundle. */
function modules(): void {
  for (const name of files(STAGE)) if (name === "🧾️packed.json" || /\.gz\.\d+$/u.test(name)) rmSync(join(STAGE, name));
  for (const [route, root] of [["🔌️plugin-modules", MODULES], ["🧩️extension-modules", EXTENSIONS]] as const) {
    if (!existsSync(root)) continue;
    for (const name of readdirSync(root)) cpSync(join(root, name), join(STAGE, route, name), { recursive: true, filter: source => !/(\.d\.ts|\.semio-artifact\.json|\/interfaces)$/u.test(source) });
  }
  const fonts = join(products, "infinite/prototype/fonts/🔤️guestslim-typst-fonts.bin");
  if (existsSync(fonts)) cpSync(fonts, join(STAGE, "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin"));
  else console.log("fonts: the typst font seed is not published; left out");
}

const HEAD = `<!--site--><title>semio · CAD — 3D editor in the browser / 3D-Editor im Browser</title>
<meta name="description" content="semio CAD: draw and edit 3D models in your browser. Your documents stay in this browser. — semio CAD: 3D-Modelle im Browser zeichnen und bearbeiten. Ihre Dokumente bleiben in diesem Browser.">
<style>#semio-boot{position:fixed;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:.75rem;padding:1.5rem;text-align:center;font:1rem system-ui,sans-serif;background:#001117;color:#f7f3e3;z-index:2147483000}#semio-boot p{margin:0;max-width:34rem}#semio-boot progress{width:min(20rem,80vw)}[data-slot="panel-tab-frame"]:has(#s-sync-status),[data-slot="navbar-item"]:has(#s-presence-peers),[data-slot="navbar-item"]:has([data-semio-hub-connection="local"]){display:none!important}</style><!--/site-->`;

const BOOT = `<!--site--><div id="semio-boot" role="status" aria-live="polite"><strong>semio CAD</strong><p lang="en">Starting the editor. The first visit downloads about 70 MB; later visits use the copy kept in this browser.</p><p lang="de">Der Editor startet. Der erste Besuch lädt etwa 70 MB; spätere Besuche nutzen die in diesem Browser gespeicherte Kopie.</p><progress aria-label="Loading / Wird geladen"></progress></div>
<script>(function(){var boot=document.getElementById("semio-boot");var lacking=[["WebAssembly JavaScript Promise Integration",typeof WebAssembly==="object"&&"Suspending" in WebAssembly],["DecompressionStream",typeof DecompressionStream==="function"],["IndexedDB",!!window.indexedDB],["Web Locks",!!(navigator.locks)],["Web Workers",typeof Worker==="function"],["a secure connection (https)",window.isSecureContext]].filter(function(row){return !row[1]}).map(function(row){return row[0]});if(lacking.length){boot.setAttribute("role","alert");boot.innerHTML='<strong>semio CAD</strong><p lang="en">This browser cannot run the editor. Use a current version of Chrome or Edge on a computer.</p><p lang="de">Dieser Browser kann den Editor nicht ausführen. Bitte eine aktuelle Version von Chrome oder Edge auf einem Computer verwenden.</p><p><small>'+lacking.join(", ")+"</small></p>";return}var timer=setInterval(function(){if(document.querySelector("#root canvas")){clearInterval(timer);boot.remove()}},250)})();</script><!--/site-->`;

/** 🧾️ Names each module's compiled bytes, which the component bridge reads to address its cores by content. */
function receipts(): void {
  for (const route of ["🔌️plugin-modules", "🧩️extension-modules"]) {
    if (!existsSync(join(STAGE, route))) continue;
    for (const name of readdirSync(join(STAGE, route))) {
      const module = join(STAGE, route, name);
      if (!existsSync(join(module, "🌉️bridge.js"))) continue;
      const core = readdirSync(module).find(file => file.endsWith(".core.wasm"))!;
      writeFileSync(join(module, "🧾️receipt.json"), JSON.stringify({ wasmSha256: createHash("sha256").update(readFileSync(join(module, core))).digest("hex") }) + "\n");
    }
  }
}

/** 🌿️ Drops the sample pictures, sample kits and tooling of other apps that the shared asset folder carries. */
function prune(): void {
  const assets = join(STAGE, "🖼️assets");
  for (const name of ["🖼️images", "📦️packages", "🏗️builder", "🌐️published-page", "🏚️abbau-aufbau", "🔍️resolver", "📛️badge"]) rmSync(join(assets, name), { recursive: true, force: true });
  for (const name of files(STAGE)) if (/\.(3dm|3dmbak|blend|gh|ghx|psd|ai)$/u.test(name)) rmSync(join(STAGE, name));
  for (const name of files(assets)) if (name.startsWith("🌱️metabolism/") && !name.endsWith("catalog.json") && !name.startsWith("🌱️metabolism/🔣️icons/")) rmSync(join(assets, name));
}

/** 🪧️ Gives the page its title, description, loading view and browser check. */
function page(): void {
  let html = readFileSync(join(STAGE, "index.html"), "utf8");
  for (const name of readdirSync(STAGE)) if (name.endsWith(".html")) rmSync(join(STAGE, name));
  html = html.replace(/<!--site-->[\s\S]*?<!--\/site-->\n?/gu, "").replace(/<title>[\s\S]*?<\/title>/u, "").replace("</head>", () => HEAD + "</head>").replace('<div id="root"></div>', () => '<div id="root"></div>\n' + BOOT);
  if (!html.includes('id="semio-boot"')) throw Error("The page has no root element to place the loading view after");
  writeFileSync(join(STAGE, "index.html"), html);
  writeFileSync(join(STAGE, "404.html"), html);
  writeFileSync(join(STAGE, ".nojekyll"), "");
}

/** 🧽️ Replaces the build machine's home folder by a neutral path of the same length, in text and in compiled cores. */
function scrub(): void {
  const home = process.env.HOME!, neutral = "/build/" + "x".repeat(home.length - 7);
  if (neutral.length !== home.length) throw Error("No neutral path of the home folder's length");
  let count = 0;
  for (const name of files(STAGE)) {
    const path = join(STAGE, name), bytes = readFileSync(path), needle = Buffer.from(home);
    let at = bytes.indexOf(needle), found = false;
    while (at >= 0) { bytes.write(neutral, at, "utf8"); found = true; count++; at = bytes.indexOf(needle, at + needle.length); }
    if (found) writeFileSync(path, bytes);
  }
  console.log(`scrubbed ${count} home paths`);
}

/** 🗜️ Packs the large cores into hashed gzip parts with the repository's packer. */
async function pack(): Promise<void> {
  const { packStaticSite } = await import(join(PLUGIN, "🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts"));
  let last = 0;
  await packStaticSite(STAGE, { partBytes: 16 * 1048576, progress: (step: any) => { if (Date.now() - last > 5000) { last = Date.now(); console.log(`packing ${Math.round(100 * step.doneBytes / step.totalBytes)} %`); } } });
}

/** 🔍️ Refuses a site that leaks local paths, the user name, maps or keys, and reports the remaining hosts. */
function scan(): void {
  const user = process.env.USER!, leaks: string[] = [], hosts = new Set<string>(), flags = new Set<string>();
  for (const name of files(STAGE)) {
    if (name.endsWith(".map")) leaks.push("source map " + name);
    if (!/\.(m?js|css|html|json|svg|txt|md|semio)$/u.test(name) && !name.endsWith(".wasm")) continue;
    const text = readFileSync(join(STAGE, name)).toString("latin1");
    for (const [label, pattern] of [["home path", /\/Users\/[A-Za-z0-9._-]+\//u], ["user name", new RegExp(`(?<![A-Za-z])${user}(?![A-Za-z])`, "u")], ["private key", /-----BEGIN [A-Z ]*PRIVATE KEY-----\s*[A-Za-z0-9+/]{40}/u], ["token", /(?:ghp|github_pat|sk-ant|sk-proj|AKIA)[A-Za-z0-9_-]{20,}/u], ["inline source map", /sourceMappingURL=data:/u]] as const) { const found = pattern.exec(text); if (found) leaks.push(`${label} in ${name}: ${JSON.stringify(text.slice(Math.max(0, found.index - 40), found.index + 60))}`); }
    for (const match of text.matchAll(/[a-z0-9.-]*semio-tech\.(?:com|net|io|org|local)/gu)) hosts.add(match[0]);
    if (/SharedArrayBuffer/u.test(text)) flags.add(name);
  }
  console.log("hosts named: " + ([...hosts].join(", ") || "none"));
  console.log("SharedArrayBuffer mentioned in: " + ([...flags].join(", ") || "none"));
  if (leaks.length) { console.log(leaks.slice(0, 30).join("\n")); throw Error(`${leaks.length} leaks`); }
}

/** 🚚️ Replaces the published files, keeping the repository, its name record and its readme. */
function publish(): void {
  for (const name of readdirSync(TARGET)) if (!KEPT.has(name)) rmSync(join(TARGET, name), { recursive: true, force: true });
  if (!existsSync(join(TARGET, ".nojekyll"))) writeFileSync(join(TARGET, ".nojekyll"), "");
  for (const name of readdirSync(STAGE)) if (!KEPT.has(name)) cpSync(join(STAGE, name), join(TARGET, name), { recursive: true });
  const rows = files(TARGET).filter(name => !name.startsWith(".git/")).map(name => ({ name, size: statSync(join(TARGET, name)).size })).sort((a, b) => b.size - a.size);
  console.log(`published ${rows.length} files, ${(rows.reduce((sum, row) => sum + row.size, 0) / 1048576).toFixed(1)} MB; biggest ${rows[0]!.name} ${(rows[0]!.size / 1048576).toFixed(1)} MB`);
}

const command = process.argv[2];
if (command === "session") session();
else if (command === "assemble") { modules(); prune(); page(); scrub(); receipts(); await pack(); scan(); }
else if (command === "publish") publish();
else throw Error("usage: publish-site.ts session|assemble|publish");
