/** 🌐️ Writes one playground distribution as a self-contained static site for one host, and serves a folder the way GitHub Pages does. */
import {chmodSync, cpSync, createReadStream, existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync} from "node:fs";
import {createServer, type Server} from "node:http";
import {basename, dirname, extname, join, relative, resolve, sep} from "node:path";
import {homedir} from "node:os";
import {gzipSync} from "node:zlib";
import {pageScript} from "./🗄️browser-storage/page-start.js";
import {BUNDLES, TREES, kept, release as releaseNames, startup} from "./🗄️browser-storage/release.mjs";
import patterns from "./🗄️browser-storage/startup.json" with {type: "json"};
import texts from "./🗄️browser-storage/texts.json" with {type: "json"};
import configuration from "./🔣️.json" with {type: "json"};

export type StaticSiteSelection = (typeof configuration.selections)[keyof typeof configuration.selections];
export type StaticSiteLimits = typeof configuration.limits;

/** 🎯️ The named selection; an unknown name is refused with the known ones. */
export function staticSiteSelection(name: string): StaticSiteSelection {
  const found = (configuration.selections as Record<string, StaticSiteSelection>)[name];
  if (!found) throw Error(`Unknown static site selection ${name}; known: ${Object.keys(configuration.selections).join(", ")}`);
  return found;
}

/** 🌲️ Every file below a folder. */
function files(folder: string): string[] {
  return readdirSync(folder, {withFileTypes: true}).flatMap(entry => entry.isDirectory() ? files(join(folder, entry.name)) : entry.name === ".DS_Store" ? [] : [join(folder, entry.name)]);
}

const escape = (text: string): string => text.replace(/&/gu, "&amp;").replace(/</gu, "&lt;").replace(/"/gu, "&quot;");

/** 📰️ Gives a built page the selection's title, descriptions and address, and lets the browser store take control before the app loads. */
export function staticSiteIndex(html: string, selection: StaticSiteSelection, first: readonly object[] = [], trees: readonly string[] = []): string {
  const clean = html.replace(/<script type="module">import \{ injectIntoGlobalHook \} from "\/@react-refresh";[\s\S]*?<\/script>\s*/u, "").replace(/<meta name="description"[^>]*>|<link rel="canonical"[^>]*>|\s*<link rel="modulepreload"[^>]*>/gu, "");
  const entry = /<script type="module" crossorigin src="([^"]+)"><\/script>/u.exec(clean);
  if (!entry || !/<title>[\s\S]*?<\/title>/u.test(clean) || !clean.includes("</head>")) throw Error("The entry page has no title, head or entry module");
  if (clean.includes("@react-refresh")) throw Error("The entry page still loads the development refresh");
  const head = [
    ...Object.entries(selection.descriptions).map(([language, text]) => `<meta name="description" lang="${language}" content="${escape(text)}">`),
    `<link rel="canonical" href="https://${selection.host}/">`,
  ].join("");
  return clean.replace(entry[0], () => pageScript(entry[1], first, trees, {...texts.page, loading: {...texts.page.loading, title: selection.loading}}))
    .replace(/<title>[\s\S]*?<\/title>/u, `<title>semio · ${escape(Object.values(selection.titles).join(" · "))}</title>`).replace("</head>", head + "</head>");
}

/** ⚖️ Every reason the folder cannot be published: a missing required file, a size limit, or a reference to another semio host in a page, script or style. */
export function staticSiteFindings(folder: string, limits: StaticSiteLimits = configuration.limits, hosts: readonly string[] = configuration.foreignHosts): string[] {
  const findings: string[] = [];
  for (const required of ["index.html", "404.html", ".nojekyll", "CNAME"]) if (!existsSync(join(folder, required))) findings.push(`missing ${required}`);
  let total = 0;
  for (const path of files(folder)) {
    const bytes = statSync(path).size, name = relative(folder, path).split(sep).join("/");
    total += bytes;
    if (bytes >= limits.fileBytes) findings.push(`${name} is ${bytes} bytes, at or above ${limits.fileBytes}`);
    if (![".html", ".js", ".mjs", ".css"].includes(extname(path))) continue;
    const text = readFileSync(path, "utf8");
    for (const host of hosts) if (text.includes("//" + host)) findings.push(`${name} refers to ${host}`);
  }
  if (total >= limits.siteBytes) findings.push(`the site is ${total} bytes, at or above ${limits.siteBytes}`);
  return findings;
}

const framework = resolve(import.meta.dirname, "../../../../🧰️framework"), personal = /\.(?:js|mjs|css|html|json|map|svg|md|txt)$/u;

/** 🗜️ Copies the bundle, packing each component core as gzip so that no engine file exceeds what a static host serves. */
async function pack(bundle: string, out: string): Promise<boolean> {
  const {browserCoreName, compressBrowserCore, gzipCoreLoader, gzipCoreSuffix} = await import(join(framework, "🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts"));
  const raw = files(bundle).map(path => relative(bundle, path)), cores = raw.filter(name => browserCoreName.test(name));
  for (const name of raw) if (!cores.includes(name) && basename(name) !== ".semio-artifact.json") {mkdirSync(dirname(join(out, name)), {recursive: true}); cpSync(join(bundle, name), join(out, name)); chmodSync(join(out, name), 0o644);}
  for (const name of cores) {mkdirSync(dirname(join(out, name)), {recursive: true}); await compressBrowserCore(join(bundle, name), join(out, name + gzipCoreSuffix));}
  for (const folder of new Set(cores.map(name => dirname(name)))) {
    const names = cores.filter(name => dirname(name) === folder).map(name => basename(name)), binding = join(out, folder, names[0]!.replace(/\.core\d*\.wasm$/u, ".js"));
    writeFileSync(binding, gzipCoreLoader(readFileSync(binding, "utf8"), names));
  }
  return cores.some(name => readFileSync(join(bundle, name)).includes("typst"));
}

/** 🕶️ Removes the building machine's paths from the texts; any that stays refuses the export. */
function scrub(out: string, sources: readonly string[]): void {
  const home = homedir(), left: string[] = [];
  for (const path of files(out).filter(name => personal.test(name))) {
    const before = readFileSync(path, "utf8");
    const after = sources.reduce((text, source) => text.replaceAll(source + "/", ""), before.replaceAll(new RegExp(`${home}/[^"'\x60\\s]*?/data[^"'\x60\\s/]*`, "gu"), "/documents"));
    if (after !== before) writeFileSync(path, after);
    if (after.includes(home + "/")) left.push(relative(out, path));
  }
  if (left.length) throw Error("Local paths in the site: " + left.slice(0, 8).join(", "));
}

/** 🖼️ Leaves out pictures no page or script names, and the typesetting fonts of a component that does not typeset. */
function prune(out: string, typesets: boolean): void {
  const texts = files(out).filter(name => /\.(?:js|css|html|json|svg)$/u.test(name) && !name.includes("🖼️assets/🖼️images")).map(name => readFileSync(name, "utf8")).join("\n");
  for (const folder of ["🖼️assets/🖼️images", "🖼️assets/🌱️metabolism"]) for (const path of existsSync(join(out, folder)) ? files(join(out, folder)) : []) {
    const file = basename(path);
    if ([file, encodeURI(file), JSON.stringify(file).slice(1, -1)].every(form => !texts.includes(form)) || /^🟦️|^🔣️\.json$/u.test(file)) rmSync(path);
  }
  const fonts = join(out, "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin");
  if (!typesets && existsSync(fonts)) {const empty = Buffer.alloc(20); empty.writeUInt32LE(1, 0); empty.writeUInt32LE(12, 4); writeFileSync(fonts, empty);}
}

/** 🗄️ Writes the service worker that keeps documents and pictures in the visitor's browser and answers the shell's document and blob routes. */
async function storageWorker(out: string, release: unknown): Promise<void> {
  const modules = join(framework, "🔨️modules");
  const hashes = files(modules).find(name => name.endsWith(".ts") && !name.includes("🧪️tests") && /export (?:function|const) blake3Hex\b/u.test(readFileSync(name, "utf8")));
  if (!hashes) throw Error("No blake3Hex in the framework");
  const built = await Bun.build({entrypoints: [join(import.meta.dirname, "🗄️browser-storage/storage-worker.ts")], target: "browser", minify: true, format: "iife", define: {SEMIO_RELEASE: JSON.stringify(release)},
    plugins: [{name: "blake3", setup(build) {build.onResolve({filter: /^semio:blake3$/u}, () => ({path: hashes}));}}]});
  if (!built.success) throw Error(built.logs.join("\n"));
  writeFileSync(join(out, "storage-worker.js"), await built.outputs[0]!.text());
}

/** 🤝️ Every component descriptor of a bundle has to speak the app channel version of the interface source it was bundled from; the shell refuses any other. */
export function staticSiteChannelFindings(bundle: string, interfaceSource: string): string[] {
  const constant = join(interfaceSource, "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts");
  const version = Number(/export const APP_CHANNEL_VERSION = (\d+);/u.exec(readFileSync(constant, "utf8"))?.[1]);
  const components = (readdirSync(bundle, {recursive: true}) as string[]).filter(name => name.endsWith("🔣️.json"))
    .map(name => ({name, spoken: JSON.parse(readFileSync(join(bundle, name), "utf8")).executionProtocol?.appChannelVersion as unknown})).filter(row => row.spoken !== undefined);
  if (!components.length) return ["the bundle holds no component descriptor with an app channel version"];
  return components.filter(row => row.spoken !== version).map(row => `${row.name} speaks app channel ${row.spoken}, the interface ${version}`);
}

/** 🛂️ The descriptors of a bundle have to be byte for byte the ones the exported component described, and declare every action the site is meant to offer:
 * a stale descriptor loses functions without any error. */
export function staticSiteDescriptorFindings(bundle: string, component: string, required: readonly string[]): string[] {
  const names = (readdirSync(bundle, {recursive: true}) as string[]).filter(name => name.endsWith("🔣️.json") && JSON.parse(readFileSync(join(bundle, name), "utf8")).executionProtocol !== undefined);
  if (!names.length) return ["the bundle holds no component descriptor"];
  const strings = (value: unknown): string[] => typeof value === "string" ? [value] : value === null || typeof value !== "object" ? [] : Object.entries(value).flatMap(([key, item]) => [key, ...strings(item)]);
  return names.flatMap(name => {
    const findings = [name, join(dirname(name), "🛂️.descriptor.semio")].filter(file => existsSync(join(bundle, file)))
      .filter(file => !readFileSync(join(bundle, file)).equals(readFileSync(join(component, basename(file))))).map(file => `${file} is not the component's own`);
    const declared = new Set(strings(JSON.parse(readFileSync(join(bundle, name), "utf8")))), missing = required.filter(action => !declared.has(action));
    return missing.length ? [...findings, `${name} lacks the actions ${missing.join(", ")}`] : findings;
  });
}

/** 📤️ Writes the finished site of a bundle into a new or empty folder; the folder appears only when it has no findings. */
export async function exportStaticSite(bundle: string, destination: string, name: string, sources: readonly string[] = [], previous?: string, starting: readonly string[] = patterns, interfaceSource?: string, component?: string): Promise<{folder: string; bytes: number; count: number; firstVisit: number}> {
  const mismatched = [...interfaceSource === undefined ? [] : staticSiteChannelFindings(bundle, interfaceSource), ...component === undefined ? [] : staticSiteDescriptorFindings(bundle, component, staticSiteSelection(name).requiredActions)];
  if (mismatched.length) throw Error(`The site cannot be published:\n${mismatched.join("\n")}`);
  const selection = staticSiteSelection(name), folder = resolve(destination), partial = folder + ".partial";
  if (!existsSync(join(bundle, "index.html"))) throw Error(`No bundle at ${bundle}: build it first`);
  if (existsSync(folder) && readdirSync(folder).length) throw Error(`${folder} is not empty`);
  rmSync(partial, {recursive: true, force: true});
  mkdirSync(partial, {recursive: true});
  const before = previous ? JSON.parse(readFileSync(join(previous, "release.json"), "utf8")) as {trees: string[]; large: Record<string, string>} : null;
  const typesets = await pack(bundle, partial);
  scrub(partial, [resolve(bundle), ...sources]);
  prune(partial, typesets);
  const named = files(partial).map(path => relative(partial, path).split(sep).join("/")).filter(path => [BUNDLES, ...TREES].includes(path.split("/")[0]!) || (!path.includes("/") && path.endsWith(".html")));
  const site = releaseNames(new Map(named.map(path => [path, readFileSync(join(partial, path))])));
  for (const tree of [BUNDLES, ...TREES]) rmSync(join(partial, tree), {recursive: true, force: true});
  for (const [path, bytes] of site.files) {mkdirSync(dirname(join(partial, path)), {recursive: true}); writeFileSync(join(partial, path), bytes);}
  const first = startup(site.files, patterns, (bytes: Buffer, path: string) => path.endsWith(".bin") ? bytes.length : gzipSync(bytes, {level: 6}).length) as {wire: number}[];
  for (const pattern of starting) if (!startup(site.files, [pattern], () => 0).length) throw Error(`No file of this site matches the start file ${pattern}`);
  const index = staticSiteIndex(readFileSync(join(partial, "index.html"), "utf8"), selection, first, site.trees);
  writeFileSync(join(partial, "index.html"), index);
  writeFileSync(join(partial, "404.html"), index);
  for (const tree of before?.trees ?? []) if (!site.trees.includes(tree)) cpSync(join(previous!, tree.slice(1, -1)), join(partial, tree.slice(1, -1)), {recursive: true});
  await storageWorker(partial, kept(site, before));
  writeFileSync(join(partial, "release.json"), JSON.stringify({trees: site.trees, large: site.large}) + "\n");
  writeFileSync(join(partial, ".nojekyll"), "");
  writeFileSync(join(partial, "CNAME"), selection.host + "\n");
  const findings = staticSiteFindings(partial);
  if (findings.length) throw Error(`The site cannot be published (kept at ${partial}):\n${findings.join("\n")}`);
  rmSync(folder, {recursive: true, force: true});
  renameSync(partial, folder);
  const all = files(folder);
  return {folder, bytes: all.reduce((sum, path) => sum + statSync(path).size, 0), count: all.length, firstVisit: first.reduce((sum, file) => sum + file.wire, 0)};
}

const TYPES: Record<string, string> = {".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".mjs": "text/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".jpg": "image/jpeg", ".woff2": "font/woff2", ".woff": "font/woff", ".ttf": "font/ttf", ".glb": "model/gltf-binary"};

/** 🖥️ A plain static server over exactly one folder: no isolation headers, directories answer with their index, anything missing answers 404.html with status 404. */
export function serveStaticSite(folder: string, port = 0): Promise<{server: Server; url: string}> {
  const root = resolve(folder);
  let torn = "";
  const server = createServer((request, response) => {
    const asked = new URL(request.url ?? "/", "http://localhost");
    if (asked.pathname === "/__break") {torn = asked.searchParams.get("part") ?? ""; response.writeHead(204).end(); return;}
    let path = "";
    try {path = resolve(root, "." + decodeURIComponent(new URL(request.url ?? "/", "http://localhost").pathname));} catch {path = "";}
    if (path !== root && !path.startsWith(root + sep)) path = "";
    if (path && existsSync(path) && statSync(path).isDirectory()) path = join(path, "index.html");
    const found = Boolean(path) && existsSync(path), file = found ? path : join(root, "404.html");
    if (!existsSync(file)) {response.writeHead(404).end(); return;}
    response.writeHead(found ? 200 : 404, {"content-type": TYPES[extname(file)] ?? "application/octet-stream", "content-length": statSync(file).size, "cache-control": "no-cache"});
    if (request.method === "HEAD") response.end();
    else if (torn && asked.pathname !== "/" && decodeURIComponent(asked.pathname).includes(torn)) {
      torn = "";
      response.write(readFileSync(file).subarray(0, Math.floor(statSync(file).size / 2)), () => response.destroy());
    } else createReadStream(file).pipe(response);
  });
  return new Promise(done => server.listen(port, "127.0.0.1", () => done({server, url: `http://127.0.0.1:${(server.address() as {port: number}).port}/`})));
}
