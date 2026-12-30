/** 🌐️ Prepares the inputs of the static CAD site and assembles the built bundle into the folder GitHub Pages serves. Called by publish-site.sh. */
import { constants, cpSync, createReadStream, existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, readlinkSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, resolve, sep } from "node:path";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { installPreparedStaticSiteV1, recoverStaticSite, withStaticSitePublicationLockV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";

const LIVE = process.env.BOOT_LIVE_ROOT!, STAGE = process.env.SITE_STAGE!, SESSION = process.env.SITE_SESSION!, TARGET = process.env.SITE_TARGET!;
const PLUGIN = join(LIVE, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const products = join(LIVE, ".cache/b/p/m"), INSTANCE = process.env.BOOT_INSTANCE ?? join(process.env.HOME!, ".sbc/i/cad");
const MODULES = join(INSTANCE, "modules"), EXTENSIONS = join(INSTANCE, "extensions"), CATALOG = join(process.env.BOOT_CATALOG_CAPTURE ?? LIVE, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const KEPT = new Set([".git", "CNAME", "README.md", ".nojekyll"]);
/** 📌️ What keeps its name from release to release: the start page and its icons, the licence text, and `cad-assets`, which saved documents name by URL (a changed file there needs a new name; publish refuses otherwise). Everything else is served from `r/<release>/`. */
const FIXED = new Set([...KEPT, "index.html", "404.html", "favicon.ico", "favicon.svg", "🔖️favicon.ico", "🛡️favicon.svg", "font-licenses.txt", "cad-assets", "r"]);
const files = (root: string, prefix = ""): string[] => readdirSync(join(root, prefix), { withFileTypes: true }).flatMap(entry => {
  const relative = prefix ? `${prefix}/${entry.name}` : entry.name;
  return entry.isDirectory() ? files(root, relative) : [relative];
});
type CatalogRow = { pluginId: string; directoryName: string; role: string; extends?: string; contributes: unknown; consumes: unknown; activationEvents: unknown; dependsOn: string[] };
const catalogRows = (): CatalogRow[] => JSON.parse(readFileSync(join(CATALOG, "🔌️plugins.json"), "utf8"));
const cadExtension = (row: CatalogRow) => row.role === "extension" && row.extends === "cad";

/** 🎮️ Writes the playground session with only the components that have a built module, so the page never asks for a missing one. */
function session(): void {
  const rows = catalogRows();
  const present = rows.filter(row => (row.pluginId === "cad" || cadExtension(row))
    && existsSync(join(cadExtension(row) ? EXTENSIONS : MODULES, row.directoryName, "🌉️bridge.js")));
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
  const rows = catalogRows();
  const extensionDirectories = new Set(rows.filter(row => row.role === "extension").map(row => row.directoryName));
  const cadExtensionDirectories = new Set(rows.filter(cadExtension).map(row => row.directoryName));
  for (const [route, root] of [["🔌️plugin-modules", MODULES], ["🧩️extension-modules", EXTENSIONS]] as const) {
    if (!existsSync(root)) continue;
    for (const name of readdirSync(root).filter(name => root === MODULES ? !extensionDirectories.has(name) : cadExtensionDirectories.has(name))) cpSync(join(root, name), join(STAGE, route, name), { recursive: true, filter: source => !/(\.d\.ts|\.semio-artifact\.json|\/interfaces)$/u.test(source.replaceAll("\\", "/")) });
  }
  const fonts = join(process.env.HOME!, ".sbc/tools/fonts/🔤️guestslim-typst-fonts.bin");
  if (existsSync(fonts)) cpSync(fonts, join(STAGE, "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin"));
  else console.log("fonts: the typst font seed is not published; left out");
}

const HEAD = `<!--site--><title>semio · CAD</title>
<meta name="description" content="semio CAD: draw and edit 3D models in your browser. Your documents stay in this browser. — semio CAD: 3D-Modelle im Browser zeichnen und bearbeiten. Ihre Dokumente bleiben in diesem Browser.">
<style>#semio-boot~[data-semio="packed-load"],[data-slot="panel-tab-frame"]:has(#s-sync-status),[data-slot="navbar-item"]:has(#s-presence-peers),[data-slot="navbar-item"]:has([data-semio-hub-connection="local"]){display:none!important}</style><!--/site-->`;

/** 🧾️ Names each module's compiled bytes, which the component bridge reads to address its cores by content. */
async function receipts(): Promise<void> {
  for (const route of ["🔌️plugin-modules", "🧩️extension-modules"]) {
    if (!existsSync(join(STAGE, route))) continue;
    for (const name of readdirSync(join(STAGE, route))) {
      const module = join(STAGE, route, name);
      if (!existsSync(join(module, "🌉️bridge.js"))) continue;
      const core = readdirSync(module).find(file => file.endsWith(".core.wasm"))!;
      const digest = createHash("sha256");
      for await (const chunk of createReadStream(join(module, core))) digest.update(chunk);
      writeFileSync(join(module, "🧾️receipt.json"), JSON.stringify({ wasmSha256: digest.digest("hex") }) + "\n");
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
  html = html.replace(/<!--recovery-->[\s\S]*?<!--\/recovery-->/gu, "").replace(/<meta charset=[^>]*>/u, meta => meta + RECOVERY);
  if (!html.includes("<!--recovery-->")) throw Error("The page has no charset declaration to follow");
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

/** 🏷️ Moves everything the page loads by name into `r/<hash of all of it>/` and rewrites the root URLs that name it, so two releases never share a URL with different content. */
function release(): string {
  const moved = readdirSync(STAGE).filter(name => !FIXED.has(name));
  const all = createHash("sha256");
  for (const name of files(STAGE).filter(name => moved.includes(name.split("/")[0]!) || name === "index.html").sort()) all.update(name + "\0").update(createHash("sha256").update(readFileSync(join(STAGE, name))).digest());
  const id = all.digest("hex").slice(0, 12), home = `r/${id}`;
  const assets = new Set(existsSync(join(STAGE, "assets")) ? readdirSync(join(STAGE, "assets")) : []);
  mkdirSync(join(STAGE, home), { recursive: true });
  for (const name of moved) renameSync(join(STAGE, name), join(STAGE, home, name));
  for (const name of files(STAGE)) {
    if (!/\.(m?js|css|html|json)$/u.test(name)) continue;
    const path = join(STAGE, name), before = readFileSync(path, "utf8");
    let text = before
      .replace(/(["'`(=])\/(🔌️plugin-modules|🧩️extension-modules|renderer-modules|🖼️assets)(?=[/"'`)?#])/gu, `$1/${home}/$2`)
      .replace(/(["'`(=])(\/?)assets\/([A-Za-z0-9_-]+\.[a-z0-9]+)/gu, (whole, open, slash, file) => assets.has(file) ? `${open}${slash}${home}/assets/${file}` : whole)
      .replace(/(["'])🧾️packed\.json(?=["'])/gu, `$1${home}/🧾️packed.json`);
    if (name.endsWith(".html")) text = text.replace(/(\[")(🔌️plugin-modules|🧩️extension-modules)\//gu, `$1${home}/$2/`).replaceAll("__SEMIO_RELEASE__", id);
    if (text !== before) writeFileSync(path, text);
  }
  console.log("release: " + id);
  return home;
}

/** 🛟️ Runs before the entry script: a file of this release that is missing or wrong reloads the start page past the cache, else says so in English and German. Once the editor is on screen nothing reloads by itself: a notice offers it. The page reloads by itself at most once in ten minutes: `sessionStorage["semio.reloads.automatic"]` is the one record of every automatic reload, shared with the restart after a stopped guest (`ShellHost/🛟️browser-recovery`). */
const RECOVERY = `<!--recovery--><script>(function(){var release="__SEMIO_RELEASE__",key="semio.reloads.automatic",limit=600000,said=false;function ready(){return!!document.querySelector("#root [data-ui-node-id]")}function afresh(){fetch(location.href,{cache:"reload"}).catch(function(){}).then(function(){location.reload()})}function notice(fatal){if(said)return;if(!document.body){addEventListener("DOMContentLoaded",function(){notice(fatal)});return}said=true;var box=document.createElement("div");box.id="semio-release";box.setAttribute("role","alert");box.style.cssText="visibility:visible;position:fixed;left:0;right:0;z-index:2147483647;display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:12px;padding:16px;border:1px solid;background:Canvas;color:CanvasText;font:14px system-ui,sans-serif;text-align:center;"+(fatal?"top:0;bottom:0":"bottom:48px");[["en",fatal?"This page could not be loaded completely.":"A new version is available. Your documents are saved in this browser."],["de",fatal?"Diese Seite konnte nicht vollst\u00e4ndig geladen werden.":"Eine neue Version ist verf\u00fcgbar. Ihre Dokumente sind in diesem Browser gespeichert."]].forEach(function(row){var line=document.createElement("span");line.lang=row[0];line.textContent=row[1];box.appendChild(line)});var button=document.createElement("button");button.type="button";button.textContent="Reload \u00b7 Neu laden";button.onclick=afresh;box.appendChild(button);document.body.appendChild(box)}function record(){try{var rows=JSON.parse(sessionStorage.getItem(key)||"[]");if(!Array.isArray(rows)||rows.some(function(row){return Date.now()-row.atMs<limit}))return false;rows.push({atMs:Date.now(),reason:"update"});sessionStorage.setItem(key,JSON.stringify(rows.slice(-8)));return true}catch(e){return false}}var going=false;function failed(){if(ready()){notice(false);return}if(going)return;if(record()){going=true;afresh()}else notice(true)}addEventListener("error",function(event){var node=event.target,url=node&&node!==window&&(node.src||node.href);if(url&&url.indexOf("/r/"+release+"/")>=0)failed()},true);addEventListener("vite:preloadError",function(event){event.preventDefault();failed()});addEventListener("unhandledrejection",function(event){var reason=event.reason,text=String(reason&&reason.message||reason);if(/dynamically imported module|Importing a module script failed|packed-load\.(missing|corrupt)/i.test(text))failed()});if(typeof BroadcastChannel==="function"){new BroadcastChannel("semio.packed-load.v1").addEventListener("message",function(event){var load=event.data;if(load&&load.stage==="failed"&&(load.code==="missing"||load.code==="corrupt"))failed()})}})();</script><!--/recovery-->`;

/** 🗜️ Packs the large cores into hashed gzip parts with the repository's packer. */
async function pack(): Promise<void> {
  const { packStaticSite } = await import(join(PLUGIN, "🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts"));
  let last = 0;
  await packStaticSite(STAGE, { partBytes: 16 * 1048576, progress: (step: any) => { if (Date.now() - last > 5000) { last = Date.now(); console.log(`packing ${Math.round(100 * step.doneBytes / step.totalBytes)} %`); } } });
}

/** 📶️ Lets the start page count the packed component: its size joins the awaited files and the loader's messages reach the page's channel. */
async function progress(home: string): Promise<void> {
  const packed = JSON.parse(readFileSync(join(STAGE, home, "🧾️packed.json"), "utf8")).files as { path: string; encodedBytes: number }[];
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

/** 📡️ The pushed branch visitors are served from, as this clone last saw it; `SITE_ONLINE` names another. */
const ONLINE = process.env.SITE_ONLINE ?? "origin/HEAD";

/** 📖️ A read-only question to the published folder's repository. */
const git = (...args: string[]): Buffer => execFileSync("git", ["-C", TARGET, ...args], { maxBuffer: 1 << 30, stdio: ["ignore", "pipe", "pipe"] });

/** 🌍️ What visitors are served now: the paths of the pushed commit that the new release must keep beside it, or `null` when nothing was ever pushed. What only lies in the folder was never online and is not kept. */
function online(): string[] | null {
  try { git("rev-parse", "--verify", "--quiet", ONLINE); } catch {
    if (git("remote").toString().trim()) throw Error(`The pushed release is unknown: ${ONLINE} does not name a commit`);
    return null;
  }
  const top = git("ls-tree", "-z", "--name-only", ONLINE).toString().split("\0").filter(Boolean);
  const release = top.includes("r") ? /\/r\/([0-9a-f]{12})\//u.exec(git("show", `${ONLINE}:index.html`).toString())?.[1] : undefined;
  if (top.includes("r") && release === undefined) throw Error("The pushed start page names no release");
  return release === undefined ? top.filter(name => !FIXED.has(name) || name === "cad-assets") : [`r/${release}`, ...top.filter(name => name === "cad-assets")];
}

/** 🚚️ Replaces the published files, keeping the repository, its name record, its readme and the release that is online, so a cached start page or an open tab still finds its files — however often this runs before a push. */
async function publish(): Promise<void> {
  const target = resolve(TARGET), source = resolve(STAGE);
  if (source === target || source.startsWith(target + sep) || target.startsWith(source + sep)) throw Error("The release and Pages checkout need separate directories");
  if (readFileSync(join(target, "CNAME"), "utf8").trim() !== "cad.semio-tech.com" || !existsSync(join(target, ".git"))) throw Error("The destination is not the CAD Pages checkout");
  await withStaticSitePublicationLockV1(target, () => publishToCheckout(target, source));
}

async function publishToCheckout(target: string, source: string): Promise<void> {
  const work = target + ".publishing", staged = join(work, "new");
  await recoverStaticSite(target);
  const status = git("status", "--porcelain=v1", "-z", "--untracked-files=all");
  const expected = process.env.SITE_REPLACE_DIGEST;
  if (expected === undefined ? status.length : checkoutDigest(target) !== expected) throw Error("The Pages checkout has local changes");
  const kept = online();
  if (kept?.includes("cad-assets") && existsSync(join(STAGE, "cad-assets"))) {
    const pushed = new Map(git("ls-tree", "-r", "-z", ONLINE, "--", "cad-assets").toString().split("\0").filter(Boolean).map(row => [row.slice(row.indexOf("\t") + 1), row.split(/\s/u)[2]!]));
    for (const name of files(STAGE, "cad-assets")) {
      const bytes = readFileSync(join(STAGE, name)), held = pushed.get(name.replaceAll("\\", "/"));
      if (held !== undefined && held !== createHash("sha1").update(`blob ${bytes.length}\0`).update(bytes).digest("hex")) throw Error("A file documents name by URL changed under the same name: " + name);
    }
  }
  mkdirSync(work);
  const controller = new AbortController();
  const cancel = () => controller.abort(new Error("CAD release installation cancelled"));
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  try {
    mkdirSync(staged);
    if (kept?.length) {
      const archive = join(work, "online.tar");
      git("archive", "--format=tar", "-o", archive, ONLINE, "--", ...kept);
      execFileSync("tar", ["-xf", archive, "-C", staged]);
      rmSync(archive);
    }
    for (const name of readdirSync(source)) if (!KEPT.has(name)) cpSync(join(source, name), join(staged, name), { recursive: true, mode: constants.COPYFILE_FICLONE });
    if (!git("status", "--porcelain=v1", "-z", "--untracked-files=all").equals(status) || (expected !== undefined && checkoutDigest(target) !== expected)) throw Error("The Pages checkout changed during staging");
    const remove = readdirSync(target).filter(name => !KEPT.has(name));
    const add = readdirSync(staged).filter(name => name !== "index.html");
    if (!existsSync(join(target, ".nojekyll"))) {
      writeFileSync(join(staged, ".nojekyll"), "");
      add.push(".nojekyll");
    }
    await installPreparedStaticSiteV1(target, { remove, add: [...add, "index.html"] }, {
      signal: controller.signal,
      progress: (done, total, name) => console.log(`Installing ${done}/${total} ${name}`),
    });
  } catch (error) {
    if (!existsSync(join(work, "journal.json"))) rmSync(work, { recursive: true, force: true });
    throw error;
  } finally {
    process.removeListener("SIGINT", cancel);
    process.removeListener("SIGTERM", cancel);
  }
  const rows = files(TARGET).filter(name => !name.startsWith(".git/")).map(name => ({ name, size: statSync(join(TARGET, name)).size })).sort((a, b) => b.size - a.size);
  console.log(`published ${rows.length} files, ${(rows.reduce((sum, row) => sum + row.size, 0) / 1048576).toFixed(1)} MB; biggest ${rows[0]!.name} ${(rows[0]!.size / 1048576).toFixed(1)} MB; kept from ${ONLINE}: ${kept?.join(", ") || "nothing"}`);
}

/** 🔏️ Identifies a previously staged checkout that the owning run can explicitly replace. */
function checkoutDigest(root: string): string {
  const hash = createHash("sha256");
  const visit = (prefix: string) => {
    for (const entry of readdirSync(join(root, prefix), { withFileTypes: true }).sort((a, b) => a.name < b.name ? -1 : Number(a.name > b.name))) {
      if (!prefix && entry.name === ".git") continue;
      const path = prefix ? `${prefix}/${entry.name}` : entry.name;
      const absolute = join(root, path);
      const info = lstatSync(absolute);
      if (!info.isFile() && !info.isDirectory() && !info.isSymbolicLink()) throw Error("Unexpected entry in the Pages checkout: " + path);
      const bytes = info.isFile() ? readFileSync(absolute) : info.isSymbolicLink() ? Buffer.from(readlinkSync(absolute)) : Buffer.alloc(0);
      hash.update(JSON.stringify([path, info.mode, bytes.length]) + "\n");
      hash.update(bytes);
      if (info.isDirectory()) visit(path);
    }
  };
  visit("");
  return hash.digest("hex");
}


/** 📑️ Produces checkout ownership evidence from the staged CAD build and the pinned deployed Git tree. */
function nativeBaseline(output: string): void {
  const host = readFileSync(join(TARGET, "CNAME"), "utf8").trim();
  if (host !== "cad.semio-tech.com") throw Error("The destination is not the CAD Pages checkout");
  const releaseFrom = (page: string): string => {
    const ids = new Set(Array.from(page.matchAll(/\/r\/([0-9a-f]{12})\//gu), match => match[1]!));
    if (ids.size !== 1) throw Error("The entry page must select one release");
    return ids.values().next().value!;
  };
  const entry = readFileSync(join(STAGE, "index.html"), "utf8");
  const release = releaseFrom(entry), commit = git("rev-parse", "--verify", ONLINE + "^{commit}").toString().trim();
  const deployedRelease = releaseFrom(git("show", commit + ":index.html").toString());
  const proof = new Map<string, { path: string; bytes: number; sha256: string }>();
  const check = (path: string): Buffer => {
    const actual = join(TARGET, path);
    if (!lstatSync(actual).isFile()) throw Error("Expected a plain checkout file: " + path);
    const bytes = readFileSync(actual);
    proof.set(path, { path, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") });
    return bytes;
  };
  for (const path of files(STAGE)) {
    if (path === "CNAME" || path === "README.md" || path.startsWith(".git/")) continue;
    const source = join(STAGE, path);
    if (!lstatSync(source).isFile() || !check(path).equals(readFileSync(source))) throw Error("Checkout differs from the verified stage: " + path);
  }
  const objectFormat = git("rev-parse", "--show-object-format").toString().trim();
  const deployedTree = git("ls-tree", "-r", "-z", commit, "--", `r/${deployedRelease}/`, "cad-assets/").toString().split("\0").filter(Boolean);
  for (const row of deployedTree) {
    const match = /^100(?:644|755) blob ([a-f0-9]+)\t(.+)$/su.exec(row);
    if (!match) throw Error("Unexpected entry in the deployed Git tree");
    const [, id, path] = match, bytes = check(path!);
    if (createHash(objectFormat).update(`blob ${bytes.length}\0`).update(bytes).digest("hex") !== id) throw Error("Checkout differs from the deployed Git tree: " + path);
  }
  if (![...proof.keys()].some(path => path.startsWith(`r/${deployedRelease}/`))) throw Error("The deployed release has no verified files");
  writeFileSync(output, JSON.stringify({ version: 1, host, release, deployedRelease, files: [...proof.values()].sort((a, b) => a.path < b.path ? -1 : Number(a.path > b.path)) }) + "\n", { flag: "wx" });
  console.log(`Verified ${proof.size} files for active ${release} and deployed ${deployedRelease} at ${commit}`);
}

const command = process.argv[2];
if (command === "session") session();
else if (command === "assemble") { modules(); licences(); prune(); page(); scrub(); await receipts(); const home = release(); await pack(); renameSync(join(STAGE, "🧾️packed.json"), join(STAGE, home, "🧾️packed.json")); await progress(home); report(); }
else if (command === "native-input") {
  if (existsSync(join(STAGE, "r")) || existsSync(join(STAGE, "semio-site.json"))) throw Error("Native packing needs an unpacked Vite build");
  modules();
  licences();
  prune();
  for (const name of readdirSync(STAGE)) if (name.endsWith(".html") && name !== "index.html") rmSync(join(STAGE, name));
  scrub();
  await receipts();
}
else if (command === "native-baseline" && process.argv[3]) nativeBaseline(process.argv[3]);
else if (command === "checkout-digest") console.log(checkoutDigest(resolve(TARGET)));
else if (command === "publish") await publish();
else throw Error("usage: publish-site.ts session|assemble|native-input|native-baseline <output>|publish|checkout-digest");
