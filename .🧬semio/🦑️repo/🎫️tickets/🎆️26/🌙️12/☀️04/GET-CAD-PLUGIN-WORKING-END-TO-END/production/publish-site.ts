/** 🌐️ Prepares the inputs of the static CAD site and assembles the built bundle into the folder GitHub Pages serves. Called by publish-site.sh. */
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";

const LIVE = process.env.BOOT_LIVE_ROOT!, STAGE = process.env.SITE_STAGE!, SESSION = process.env.SITE_SESSION!, TARGET = process.env.SITE_TARGET!;
const PLUGIN = join(LIVE, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const products = join(LIVE, ".cache/b/p/m"), INSTANCE = process.env.BOOT_INSTANCE ?? join(process.env.HOME!, ".sbc/i/cad");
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
  const fonts = join(process.env.HOME!, ".sbc/tools/fonts/🔤️guestslim-typst-fonts.bin");
  if (existsSync(fonts)) cpSync(fonts, join(STAGE, "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin"));
  else console.log("fonts: the typst font seed is not published; left out");
}

const HEAD = `<!--site--><title>semio · CAD</title>
<meta name="description" content="semio CAD: draw and edit 3D models in your browser. Your documents stay in this browser. — semio CAD: 3D-Modelle im Browser zeichnen und bearbeiten. Ihre Dokumente bleiben in diesem Browser.">
<style>#semio-boot~[data-semio="packed-load"],[data-slot="panel-tab-frame"]:has(#s-sync-status),[data-slot="navbar-item"]:has(#s-presence-peers),[data-slot="navbar-item"]:has([data-semio-hub-connection="local"]){display:none!important}</style><!--/site-->`;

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

/** 📜️ The licence file the font files travel with: the copyright line of every family read from the fonts themselves, the OFL text and the typst font notices. */
function licences(): void {
  const lines = new Set<string>();
  for (const name of files(STAGE)) {
    if (!/\.(ttf|otf)$/u.test(name)) continue;
    const bytes = readFileSync(join(STAGE, name));
    for (let table = 0; table < bytes.readUInt16BE(4); table++) {
      if (bytes.toString("latin1", 12 + 16 * table, 16 + 16 * table) !== "name") continue;
      const at = bytes.readUInt32BE(20 + 16 * table), strings = at + bytes.readUInt16BE(at + 4);
      for (let record = 0; record < bytes.readUInt16BE(at + 2); record++) {
        const row = at + 6 + 12 * record;
        if (bytes.readUInt16BE(row) !== 3 || bytes.readUInt16BE(row + 6) !== 0) continue;
        const start = strings + bytes.readUInt16BE(row + 10), text = Buffer.from(bytes.subarray(start, start + bytes.readUInt16BE(row + 8))).swap16().toString("utf16le").replace(/ ?<[^>]*@[^>]*>|\([^)]*@[^)]*\)/gu, "");
        lines.add(text);
      }
    }
  }
  const ofl = readFileSync(join(LIVE, "🧰️framework/🔨️modules/📚️compiler/🌍️world/🔤️fonts/NotoOFL.txt"), "utf8");
  const typst = join(LIVE, ".cache/b/r/m/cargo/home/registry/src"), crate = existsSync(typst) ? readdirSync(typst).map(name => join(typst, name, "typst-assets-0.14.2")).find(path => existsSync(path)) : undefined;
  const notices = crate ? ["NOTICE", "LICENSE"].filter(name => existsSync(join(crate, name))).map(name => readFileSync(join(crate, name), "utf8")) : [];
  writeFileSync(join(STAGE, "font-licenses.txt"), ["Fonts in this site / Schriften dieser Website", "", ...[...lines].sort(), "", ofl.slice(ofl.indexOf("SIL OPEN FONT LICENSE Version")), "", "Typst font seed (typst-assets 0.14.2)", "", ...notices].join("\n"));
}

/** 🌿️ Keeps only file types the editor requests at run time, and one web format of every font. */
function prune(): void {
  const assets = join(STAGE, "🖼️assets");
  for (const name of ["🖼️images", "📦️packages", "🏗️builder", "🌐️published-page", "🏚️abbau-aufbau", "🔍️resolver", "📛️badge", "🗺️tile-proxy", "🎯️concepts", "👋️introduction"]) rmSync(join(assets, name), { recursive: true, force: true });
  rmSync(join(STAGE, "cad-assets/📥️samples"), { recursive: true, force: true });
  if (existsSync(join(assets, "LICENSE.md"))) cpSync(join(assets, "LICENSE.md"), join(assets, "LICENSE.txt"));
  const entry = files(STAGE).filter(name => name.startsWith("assets/") && /\.m?js$/u.test(name)).map(name => readFileSync(join(STAGE, name), "utf8")).join("\n");
  const allowed = /\.(m?js|css|html|json|wasm|svg|png|ico|woff2|txt|semio)$/u;
  const declared = (name: string) => name === ".nojekyll" || name === "🖼️assets/🥽️mesh/🧊️placeholder.glb" || name.endsWith("guestslim-typst-fonts.bin")
    || /^renderer-modules\/(canvas-fonts|compiler-fonts)\/[^/]+\.(ttf|otf)$/u.test(name) || name === "renderer-modules/emoji-fallback/🔤️outline.ttf"
    || /^renderer-modules\/package-assets\/.*📚️compiler\/.*\.(otf|ttf)$/u.test(name) || (name.startsWith("assets/") && /\.(ttf|woff)$/u.test(name) && entry.includes(name.slice("assets/".length)));
  for (const name of files(STAGE)) {
    if (name.endsWith(".css")) {
      const path = join(STAGE, name);
      writeFileSync(path, readFileSync(path, "utf8").replace(/,\s*url\(["']?[^)"']*\.(?:woff|ttf)["']?\)\s*format\(["'][^"']*["']\)/gu, ""));
    }
  }
  for (const name of files(STAGE)) if (!declared(name) && (!allowed.test(name) || (name.startsWith("renderer-modules/emoji-fallback/") && !name.endsWith(".ttf")))) rmSync(join(STAGE, name));
}

/** 🪧️ Gives the page its title, description, loading view and browser check. */
function page(): void {
  let html = readFileSync(join(STAGE, "index.html"), "utf8");
  for (const name of readdirSync(STAGE)) if (name.endsWith(".html")) rmSync(join(STAGE, name));
  html = html.replace(/<!--site-->[\s\S]*?<!--\/site-->\n?/gu, "").replace(/<title>[\s\S]*?<\/title>/u, "").replace("</head>", () => HEAD + "</head>");
  if (!/files:\[.*?\],requirements:/u.test(html)) throw Error("The page has no boot progress script");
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

/** 📶️ Lets the start page count the packed component: its size joins the awaited files and the loader's messages reach the page's channel. */
async function progress(): Promise<void> {
  const packed = JSON.parse(readFileSync(join(STAGE, "🧾️packed.json"), "utf8")).files as { path: string; encodedBytes: number }[];
  const source = JSON.parse(readFileSync(join(PLUGIN, "🌐️browser-bundle/📦️distribution/🗜️packed/🧬️schema/🔣️.json"), "utf8")).$defs.PackedSitePolicyV1.const.channel;
  const { BOOT_PROGRESS_CHANNEL } = await import(join(LIVE, "🧰️framework/🔨️modules/🚥️boot-progress/🟦️.ts"));
  const awaited = packed.filter(file => file.path.includes("🔌️plugin-modules")).map(file => [file.path, file.encodedBytes]);
  if (!awaited.length) throw Error("No packed component to wait for");
  const relay = `<!--relay--><script>(function(){var from=new BroadcastChannel(${JSON.stringify(source)}),to=new BroadcastChannel(${JSON.stringify(BOOT_PROGRESS_CHANNEL)});from.addEventListener("message",function(event){var load=event.data;if(!load||load.kind!=="load")return;if(load.stage==="ready"){to.postMessage({url:load.file,loaded:load.totalBytes});from.close();to.close()}else to.postMessage(load.stage==="failed"?{url:load.file,failed:true}:{url:load.file,loaded:load.loadedBytes})})})();</script><!--/relay-->`;
  for (const name of ["index.html", "404.html"]) {
    const html = readFileSync(join(STAGE, name), "utf8").replace(/<!--relay-->[\s\S]*?<!--\/relay-->/gu, "");
    const found = /files:(\[.*?\]),requirements:/u.exec(html);
    if (!found) throw Error("The page has no boot progress script");
    const files = (JSON.parse(found[1]!) as [string, number][]).filter(([path]) => !packed.some(file => file.path === path));
    writeFileSync(join(STAGE, name), html.replace(found[0], () => `files:${JSON.stringify([...files, ...awaited])},requirements:`).replace("</head>", () => relay + "</head>"));
  }
}

/** 🔍️ Reports the semio hosts the site names and any use of shared memory; leaks are refused by check-site.py. */
function report(): void {
  const hosts = new Set<string>(), flags = new Set<string>();
  for (const name of files(STAGE)) {
    if (!/\.(m?js|css|html|json|wasm)$/u.test(name)) continue;
    const text = readFileSync(join(STAGE, name)).toString("latin1");
    for (const match of text.matchAll(/[a-z0-9.-]*semio-tech\.(?:com|net|io|org|local)/gu)) hosts.add(match[0]);
    if (/SharedArrayBuffer/u.test(text)) flags.add(name);
  }
  console.log("hosts named: " + ([...hosts].join(", ") || "none"));
  console.log("SharedArrayBuffer mentioned in: " + ([...flags].join(", ") || "none"));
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
else if (command === "assemble") { modules(); licences(); prune(); page(); scrub(); receipts(); await pack(); await progress(); report(); }
else if (command === "publish") publish();
else throw Error("usage: publish-site.ts session|assemble|publish");
