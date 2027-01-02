/** 🌐️ Writes one playground distribution as a self-contained static site for one host, and serves a folder the way GitHub Pages does. */
import {chmodSync, closeSync, cpSync, createReadStream, existsSync, lstatSync, mkdirSync, mkdtempSync, openSync, readFileSync, readSync, readdirSync, renameSync, rmSync, rmdirSync, statSync, writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {createServer, type Server} from "node:http";
import {basename, dirname, extname, join, relative, resolve, sep} from "node:path";
import {homedir} from "node:os";
import {compose} from "node:stream";
import {Script} from "node:vm";
import {constants, createGunzip, createGzip} from "node:zlib";
import type {AppDefinition} from "@semio-tech/framework";
import {resolveManifestApp} from "../../../../🧰️framework/🔨️modules/🛂️manifest/🧺️action-sets/🟦️.ts";
import {pageScript} from "./🗄️browser-storage/page-start.js";
import {BUNDLES, LARGE, PLUGINS, TREES, kept, release as releaseNames, servedTreeDigest, startup} from "./🗄️browser-storage/release.mjs";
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
  return readdirSync(folder, {withFileTypes: true}).flatMap(entry => {
    if (entry.name === ".git" || entry.name === ".DS_Store") return [];
    const path = join(folder, entry.name);
    return entry.isDirectory() ? files(path) : [path];
  });
}

/** 🧮️ Hashes a file using the caller's reusable buffer. */
function fileDigest(file: string, buffer: Buffer): string {
  const hash = createHash("sha256"), handle = openSync(file, "r");
  try {
    for (let bytes = readSync(handle, buffer); bytes > 0; bytes = readSync(handle, buffer)) hash.update(buffer.subarray(0, bytes));
    return hash.digest("hex").slice(0, 16);
  } finally {closeSync(handle);}
}

const escape = (text: string): string => text.replace(/&/gu, "&amp;").replace(/</gu, "&lt;").replace(/"/gu, "&quot;");
const releaseTreeMatches = (tree: unknown, root: string): tree is string => typeof tree === "string" && tree.startsWith(`/${root}.`) && /^[0-9a-f]{16}\/$/u.test(tree.slice(root.length + 2));
const moduleEntry = /<script type="module" crossorigin src="([^"]+)"><\/script>/u;

/** 🚦️ Uses the owned Vite page's entry, preloads and styles with the required Energy runtime assets. */
export function ownedBundleStartupV1(html: string): readonly string[] {
  const entry = moduleEntry.exec(html)?.[1];
  if (!entry) throw Error("The owned bundle has no entry module");
  const assets = [entry];
  for (const [link] of html.matchAll(/<link\b[^>]*>/gu)) {
    if (!/\srel="(?:modulepreload|stylesheet)"/u.test(link)) continue;
    const href = /\shref="([^"]+)"/u.exec(link)?.[1];
    if (!href) throw Error("An owned bundle startup link has no address");
    assets.push(href);
  }
  const exact = assets.map(address => {
    const path = decodeURIComponent(address).replace(/^\.?\//u, "");
    const [tree, ...parts] = path.split("/");
    if (!releaseTreeMatches(`/${tree}/`, BUNDLES) || !parts.length || parts.some(part => !part || part === "." || part === ".." || /[\\*?#]/u.test(part))) {
      throw Error(`Startup asset outside the published bundle: ${address}`);
    }
    return path;
  });
  const backbone = `${BUNDLES}.*/🧵️backbone-worker-*.js`;
  return [...patterns.filter(pattern => !pattern.startsWith(`${BUNDLES}.`) || pattern === backbone), ...new Set(exact)];
}

/** 📰️ Gives a built page the selection's title, descriptions and address, and lets the browser store take control before the app loads. */
export function staticSiteIndex(html: string, selection: StaticSiteSelection, first: readonly object[] = [], trees: readonly string[] = [], previewPath?: string): string {
  const clean = html.replace(/(<html\b[^>]*?)\s+lang=(?:"[^"]*"|'[^']*')/iu, "$1")
    .replace(/<script type="module">import \{ injectIntoGlobalHook \} from "\/@react-refresh";[\s\S]*?<\/script>\s*/u, "")
    .replace(/<meta name="(?:description|semio-default-example)"[^>]*>|<link rel="canonical"[^>]*>|\s*<link\b(?=[^>]*\srel="modulepreload")[^>]*>/gu, "");
  const entry = moduleEntry.exec(clean);
  if (!entry || !/<title>[\s\S]*?<\/title>/u.test(clean) || !clean.includes("</head>")) throw Error("The entry page has no title, head or entry module");
  if (clean.includes("@react-refresh")) throw Error("The entry page still loads the development refresh");
  const homepage = `https://${selection.host}/`, title = Object.values(selection.titles).join(" · ");
  const social = previewPath === undefined ? [] : ([
    ["og:type", "website"],
    ["og:url", homepage],
    ["og:title", title],
    ["og:description", Object.values(selection.descriptions).join(" / ")],
    ["og:image", new URL(previewPath, homepage).href],
    ["og:image:type", "image/png"],
    ["og:image:width", String(selection.preview.width)],
    ["og:image:height", String(selection.preview.height)],
    ["og:image:alt", Object.values(selection.preview.alt).join(" / ")],
  ] as const).map(([property, content]) => `<meta property="${property}" content="${escape(content)}">`);
  const head = [
    ...Object.entries(selection.descriptions).map(([language, text]) => `<meta name="description" lang="${language}" content="${escape(text)}">`),
    `<meta name="semio-default-example" content="${escape(selection.defaultExample)}">`,
    `<link rel="canonical" href="${homepage}">`,
    ...social,
    ...previewPath === undefined ? [] : ['<meta name="twitter:card" content="summary_large_image">'],
  ].join("");
  return clean.replace(entry[0], () => pageScript(entry[1], first, trees, {...texts.page, loading: {...texts.page.loading, title: selection.loading}}, selection.titles))
    .replace(/<title>[\s\S]*?<\/title>/u, `<title>semio · ${escape(title)}</title>`).replace("</head>", head + "</head>");
}

/** ⚖️ Finds missing or altered release files, size violations, and references to other semio hosts. */
export function staticSiteFindings(folder: string, limits: StaticSiteLimits = configuration.limits, hosts: readonly string[] = configuration.foreignHosts): string[] {
  const findings: string[] = [], buffer = Buffer.allocUnsafe(64 * 1024);
  for (const required of ["index.html", "404.html", ".nojekyll", "CNAME", "storage-worker.js"]) if (!existsSync(join(folder, required))) findings.push(`missing ${required}`);
  const worker = join(folder, "storage-worker.js"), workerInfo = statSync(worker, {throwIfNoEntry: false});
  if (workerInfo && (!workerInfo.isFile() || workerInfo.size === 0)) findings.push("storage-worker.js is not a valid classic script");
  else if (workerInfo && workerInfo.size < limits.fileBytes) try {
    new Script(readFileSync(worker, "utf8"), {filename: worker});
  } catch {findings.push("storage-worker.js is not a valid classic script");}
  const manifest = join(folder, "release.json"), manifestInfo = statSync(manifest, {throwIfNoEntry: false});
  if (!manifestInfo) findings.push("missing release.json");
  else if (!manifestInfo.isFile()) findings.push("invalid release.json: not a file");
  else if (manifestInfo.size < limits.fileBytes) try {
    const release = JSON.parse(readFileSync(manifest, "utf8"));
    if (!Array.isArray(release?.trees) || !release.trees.length || !release.large || typeof release.large !== "object" || Array.isArray(release.large)) throw Error("expected trees and large files");
    const trees: string[] = [];
    for (const tree of release.trees) {
      if (![BUNDLES, ...TREES].some(root => releaseTreeMatches(tree, root))) {
        findings.push("invalid release tree " + JSON.stringify(tree));
        continue;
      }
      trees.push(tree);
      const directory = join(folder, tree.slice(1, -1));
      if (!statSync(directory, {throwIfNoEntry: false})?.isDirectory()) {
        findings.push(`missing release tree ${tree}`);
        continue;
      }
      const treeFiles = files(directory);
      for (const file of treeFiles) {
        if (statSync(file).size < LARGE) continue;
        const path = tree + relative(directory, file).split(sep).join("/");
        if (!Object.hasOwn(release.large, path)) findings.push(`missing release digest ${path}`);
      }
      if (treeFiles.some(file => statSync(file).size >= limits.fileBytes)) continue;
      const names = treeFiles.map(file => relative(directory, file).split(sep).join("/"));
      if (servedTreeDigest(tree.slice(1, -1), names, (name: string) => readFileSync(join(directory, name), "utf8"), (name: string) => fileDigest(join(directory, name), buffer)) !== tree.slice(-17, -1)) findings.push(`release tree digest mismatch ${tree}`);
    }
    const index = join(folder, "index.html"), indexInfo = statSync(index, {throwIfNoEntry: false});
    if (indexInfo && !indexInfo.isFile()) findings.push("index.html is not a file");
    else if (indexInfo && indexInfo.size < limits.fileBytes) {
      const source = /\(\) => import\(("(?:[^"\\]|\\.)*")\)/u.exec(readFileSync(index, "utf8"))?.[1];
      if (!source) findings.push("missing release entry in index.html");
      else {
        const entry = decodeURIComponent(JSON.parse(source));
        if (!trees.some(tree => releaseTreeMatches(tree, BUNDLES) && entry.startsWith(tree))) findings.push(`unlisted release entry ${entry}`);
        else if (!statSync(join(folder, entry.slice(1)), {throwIfNoEntry: false})?.isFile()) findings.push(`missing release entry ${entry}`);
      }
    }
    for (const [path, expected] of Object.entries(release.large)) {
      if (!trees.some(tree => path.startsWith(tree)) || path.split("/").some(part => part === ".." || part === "." || part.includes("\\"))) {
        findings.push(`invalid release file ${path}`);
        continue;
      }
      const file = join(folder, path.slice(1)), info = statSync(file, {throwIfNoEntry: false});
      if (!info?.isFile()) findings.push(`missing release file ${path}`);
      else if (typeof expected !== "string" || !/^[0-9a-f]{16}$/u.test(expected)) findings.push(`invalid release digest ${path}`);
      else if (info.size < limits.fileBytes && fileDigest(file, buffer) !== expected) findings.push(`release digest mismatch ${path}`);
    }
  } catch (error) {
    findings.push(`invalid release.json: ${error instanceof Error ? error.message : String(error)}`);
  }
  let total = 0;
  for (const path of files(folder)) {
    const bytes = statSync(path).size, name = relative(folder, path).split(sep).join("/");
    total += bytes;
    if (bytes >= limits.fileBytes) {
      findings.push(`${name} is ${bytes} bytes, at or above ${limits.fileBytes}`);
      continue;
    }
    if (![".html", ".js", ".mjs", ".css"].includes(extname(path))) continue;
    const text = readFileSync(path, "utf8");
    for (const host of hosts) if (text.includes("//" + host)) findings.push(`${name} refers to ${host}`);
  }
  if (total >= limits.siteBytes) findings.push(`the site is ${total} bytes, at or above ${limits.siteBytes}`);
  return findings;
}

const framework = resolve(import.meta.dirname, "../../../../🧰️framework"), personal = /\.(?:js|mjs|css|html|json|map|svg|md|txt)$/u;

/** 🔎️ Tests for the typesetting marker without materializing the component in memory. */
async function coreUsesTypesetting(file: string, compressed: boolean): Promise<boolean> {
  const needle = Buffer.from("typst"), overlap = needle.length - 1;
  const source = createReadStream(file, {highWaterMark: 64 * 1024});
  const bytes = compressed ? compose(source, createGunzip()) : source;
  let tail = Buffer.alloc(0), found = false;
  for await (const chunk of bytes) {
    if (found) continue;
    found = chunk.includes(needle) || Buffer.concat([tail, chunk.subarray(0, overlap)]).includes(needle);
    tail = (chunk.length >= overlap ? chunk : Buffer.concat([tail, chunk])).subarray(-overlap);
  }
  return found;
}

/** 🗜️ Copies the bundle, packing each component core as gzip so that no engine file exceeds what a static host serves. */
async function pack(bundle: string, out: string): Promise<boolean> {
  const {browserCoreName, compressBrowserCore, gzipCoreLoader, gzipCoreSuffix, isCompressedBrowserCore} = await import(join(framework, "🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts"));
  const raw = files(bundle).map(path => relative(bundle, path)), cores = raw.filter(name => browserCoreName.test(name));
  for (const name of raw) if (!cores.includes(name) && basename(name) !== ".semio-artifact.json") {mkdirSync(dirname(join(out, name)), {recursive: true}); cpSync(join(bundle, name), join(out, name)); chmodSync(join(out, name), 0o644);}
  for (const name of cores) {mkdirSync(dirname(join(out, name)), {recursive: true}); await compressBrowserCore(join(bundle, name), join(out, name + gzipCoreSuffix), undefined, constants.Z_BEST_COMPRESSION);}
  for (const folder of new Set(cores.map(name => dirname(name)))) {
    const names = cores.filter(name => dirname(name) === folder).map(name => basename(name)), binding = join(out, folder, names[0]!.replace(/\.core\d*\.wasm$/u, ".js"));
    writeFileSync(binding, gzipCoreLoader(readFileSync(binding, "utf8"), names));
  }
  for (const name of raw) {
    const compressed = isCompressedBrowserCore(name);
    if ((compressed || browserCoreName.test(name)) && await coreUsesTypesetting(join(bundle, name), compressed)) return true;
  }
  return false;
}

/** 🕶️ Removes the building machine's paths from the texts; any that stays refuses the export. */
function scrub(out: string, sources: readonly string[]): void {
  const sourcePrefixes = [...new Set(sources.flatMap(sourcePathPrefixes))].sort((a, b) => b.length - a.length);
  const home = sourcePathPrefixes(homedir()), left: string[] = [];
  const data = home.map(prefix => {
    const escaped = (value: string) => value.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
    const separator = prefix.endsWith("\\\\") ? "\\\\" : prefix.endsWith("\\") ? "\\" : "/";
    return new RegExp(String.raw`${escaped(prefix)}(?:[^"'\x60\r\n]*?${escaped(separator)})?data[^"'\x60\s/\\]*`, "gu");
  });
  for (const path of files(out).filter(name => personal.test(name))) {
    const before = readFileSync(path, "utf8");
    const after = sourcePrefixes.reduce((text, prefix) => text.replaceAll(prefix, ""), data.reduce((text, directory) => text.replaceAll(directory, "/documents"), before));
    if (after !== before) writeFileSync(path, after);
    if (home.some(prefix => after.includes(prefix))) left.push(relative(out, path));
  }
  if (left.length) throw Error("Local paths in the site: " + left.slice(0, 8).join(", "));
}

/** 🧭️ Prefixes a bundler can write for an absolute source root in text, escaped strings and URLs. */
function sourcePathPrefixes(root: string): string[] {
  const windows = /^[A-Za-z]:[\\/]|^\\\\/u.test(root);
  const path = (windows ? root.replaceAll("\\", "/") : root).replace(/\/+$/u, "");
  if (!path) return [];
  const slash = `${path}/`, encoded = slash.split("/").map(encodeURIComponent).join("/").replace(/^([A-Za-z])%3A/u, "$1:");
  const asUrl = (value: string) => value.startsWith("//") ? `file:${value}` : `file://${windows ? "/" : ""}${value}`;
  const backslash = slash.replaceAll("/", "\\");
  return [...new Set([asUrl(slash), asUrl(encoded), slash, encoded, ...windows ? [backslash, backslash.replaceAll("\\", "\\\\")] : []])];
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
export async function writeStaticSiteStorageWorker(out: string, release: Readonly<{trees: readonly string[]; large: Readonly<Record<string, string>>}>, index: string): Promise<void> {
  const built = await Bun.build({entrypoints: [join(import.meta.dirname, "🗄️browser-storage/storage-worker.ts")], target: "browser", minify: true, format: "iife", define: {SEMIO_RELEASE: JSON.stringify(release), SEMIO_RELEASE_PAGE: JSON.stringify(index)}});
  if (!built.success) throw Error(built.logs.join("\n"));
  const file = join(out, "storage-worker.js"), source = await built.outputs[0]!.text();
  new Script(source, {filename: file});
  writeFileSync(file, source);
}

/** 📂️ Reads plugin descriptors from the distribution or the installed active release tree. */
function staticSiteDescriptorFiles(bundle: string): string[] {
  const release = join(bundle, "release.json");
  const trees = existsSync(release) ? (JSON.parse(readFileSync(release, "utf8")).trees as unknown[]).filter(tree => releaseTreeMatches(tree, PLUGINS)) : [`/${PLUGINS}/`];
  return trees.flatMap(tree => {
    const directory = join(bundle, tree.slice(1, -1));
    return existsSync(directory) ? files(directory).filter(file => basename(file) === "🔣️.json") : [];
  });
}

/** 🤝️ Every component descriptor of a bundle has to speak the app channel version of the interface source it was bundled from; the shell refuses any other. */
export function staticSiteChannelFindings(bundle: string, interfaceSource: string): string[] {
  const constant = join(interfaceSource, "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts");
  const version = Number(/export const APP_CHANNEL_VERSION = (\d+);/u.exec(readFileSync(constant, "utf8"))?.[1]);
  const components = staticSiteDescriptorFiles(bundle).map(file => ({name: relative(bundle, file).split(sep).join("/"), spoken: JSON.parse(readFileSync(file, "utf8")).executionProtocol?.appChannelVersion as unknown})).filter(row => row.spoken !== undefined);
  if (!components.length) return ["the bundle holds no component descriptor with an app channel version"];
  return components.filter(row => row.spoken !== version).map(row => `${row.name} speaks app channel ${row.spoken}, the interface ${version}`);
}

/** 🛂️ Matches each published plugin to its own described component and verifies the main editor's required actions. */
export function staticSiteDescriptorFindings(bundle: string, components: readonly string[], selection: Pick<StaticSiteSelection, "variant" | "editor" | "requiredActions"> &
  Partial<Pick<StaticSiteSelection, "requiredActionInputs">>): string[] {
  const {variant: primary, editor, requiredActions, requiredActionInputs = []} = selection;
  const findings: string[] = [], sources = new Map<string, {folder: string; bytes: Buffer}>(), seen = new Set<string>();
  for (const folder of components) {
    const bytes = readFileSync(join(folder, "🔣️.json"));
    const id = JSON.parse(bytes.toString("utf8")).manifest?.pluginId;
    if (typeof id !== "string" || !id) findings.push(`invalid descriptor source ${folder}`);
    else if (sources.has(id)) findings.push(`duplicate descriptor source for ${id}`);
    else sources.set(id, {folder, bytes});
  }
  const list = <T>(values: readonly T[] | undefined): readonly T[] => Array.isArray(values) ? values : [];
  for (const file of staticSiteDescriptorFiles(bundle)) {
    const bytes = readFileSync(file), descriptor = JSON.parse(bytes.toString("utf8"));
    if (descriptor.executionProtocol === undefined) continue;
    const name = relative(bundle, file).split(sep).join("/"), id = descriptor.manifest?.pluginId;
    if (typeof id !== "string" || !id) {
      findings.push(`invalid component identity in ${name}`);
      continue;
    }
    if (seen.has(id)) findings.push(`duplicate component descriptor ${id}`);
    seen.add(id);
    const source = sources.get(id);
    if (source === undefined) findings.push(`no descriptor source for ${id}`);
    else {
      if (!bytes.equals(source.bytes)) findings.push(`${name} is not the component's own`);
      const binary = join(dirname(file), "🛂️.descriptor.semio"), original = join(source.folder, basename(binary));
      const pack = relative(bundle, binary).split(sep).join("/"), published = statSync(binary, {throwIfNoEntry: false}), expected = statSync(original, {throwIfNoEntry: false});
      if (!published?.isFile() || !published.size) findings.push(`missing published Pack descriptor ${pack}`);
      if (!expected?.isFile() || !expected.size) findings.push(`missing component Pack descriptor for ${id}`);
      if (published?.isFile() && published.size && expected?.isFile() && expected.size && !readFileSync(binary).equals(readFileSync(original))) findings.push(`${pack} is not the component's own`);
    }
    if (id === primary) {
      const apps = list<AppDefinition>(descriptor.manifest?.apps).filter(app => app?.id === editor);
      const selectedApp = apps[0];
      if (apps.length !== 1 || selectedApp?.role !== "editor") {
        findings.push(`${name} must declare exactly one editor ${editor}`);
        continue;
      }
      const app = resolveManifestApp(descriptor.manifest, selectedApp);
      const actions = [
        ...list(app.actions), ...list(app.commands),
        ...list(app.modes).flatMap(mode => list(mode?.commands)),
        ...list(app.windowKinds).flatMap(kind => list(kind?.actions)),
      ];
      const declared = new Set(actions.map(action => action?.id));
      const missing = requiredActions.filter(action => !declared.has(action));
      if (missing.length) findings.push(`${name} lacks the actions ${missing.join(", ")}`);
      for (const {action, fields} of requiredActionInputs) {
        const matches = actions.filter(candidate => candidate?.id === action);
        if (matches.length !== 1) {
          findings.push(`${name} must declare exactly one action ${action}`);
          continue;
        }
        for (const field of fields) {
          const inputs = list(matches[0]?.args).filter(argument => argument?.id === field.id);
          const input = inputs[0];
          if (inputs.length !== 1 || input?.required !== true || input.nullable === true || input.schema?.kind !== field.kind) {
            findings.push(`${name} action ${action} must require input ${field.id} as ${field.kind}`);
            continue;
          }
          if (field.values) {
            const values = input.schema.kind === "string" ? list(input.schema.options).map(option => option?.value) : [];
            if (values.length !== field.values.length || field.values.some(value => !values.includes(value))) {
              findings.push(`${name} action ${action} input ${field.id} must offer ${field.values.join(", ")}`);
            }
          }
        }
      }
    }
  }
  for (const id of new Set([primary, ...sources.keys()])) if (!seen.has(id)) findings.push(`missing component descriptor ${id}`);
  return findings;
}

/** 📤️ Writes the finished site of a bundle into a new or empty folder; the folder appears only when it has no findings. */
export async function exportStaticSite(bundle: string, destination: string, name: string, sources: readonly string[] = [], previous?: string, starting: readonly string[] | "owned-bundle" = patterns, interfaceSource?: string, components?: readonly string[]): Promise<{folder: string; bytes: number; count: number; firstVisit: number}> {
  const selection = staticSiteSelection(name);
  const componentFindings = (root: string): string[] => [
    ...interfaceSource === undefined ? [] : staticSiteChannelFindings(root, interfaceSource),
    ...components === undefined ? [] : staticSiteDescriptorFindings(root, components, selection),
  ];
  const mismatched = componentFindings(bundle);
  if (mismatched.length) throw Error(`The site cannot be published:\n${mismatched.join("\n")}`);
  const folder = resolve(destination);
  if (!existsSync(join(bundle, "index.html"))) throw Error(`No bundle at ${bundle}: build it first`);
  const existing = lstatSync(folder, {throwIfNoEntry: false});
  if (existing && (!existing.isDirectory() || readdirSync(folder).length)) throw Error(`${folder} is not empty`);
  mkdirSync(dirname(folder), {recursive: true});
  const partial = mkdtempSync(folder + ".partial-");
  let cleanPartial = true;
  try {
    const before = previous ? JSON.parse(readFileSync(join(previous, "release.json"), "utf8")) as {trees: string[]; large: Record<string, string>} : null;
    const typesets = await pack(bundle, partial);
    scrub(partial, [resolve(bundle), ...sources]);
    prune(partial, typesets);
    const roots = [BUNDLES, ...TREES];
    const named = files(partial).map(path => relative(partial, path).split(sep).join("/")).filter(path => roots.includes(path.split("/")[0]!) || (!path.includes("/") && path.endsWith(".html")));
    const preview = `site-previews/${selection.variant}.png`, previewSource = resolve(import.meta.dirname, "../../../..", selection.preview.source);
    const image = readFileSync(previewSource);
    if (image.length < 24 || image.readBigUInt64BE(0) !== 0x89504e470d0a1a0an || image.toString("ascii", 12, 16) !== "IHDR"
        || image.readUInt32BE(16) !== selection.preview.width || image.readUInt32BE(20) !== selection.preview.height) {
      throw Error(`The authored share image has unexpected PNG dimensions: ${selection.preview.source}`);
    }
    const previewFile = join(partial, "🖼️assets", preview);
    if (existsSync(previewFile)) throw Error(`The bundle already supplies the site preview ${preview}`);
    mkdirSync(dirname(previewFile), {recursive: true});
    writeFileSync(previewFile, image);
    named.push(`🖼️assets/${preview}`);
    const buffer = Buffer.allocUnsafe(64 * 1024);
    const site = releaseNames(named, {
      readText: (name: string) => readFileSync(join(partial, name), "utf8"),
      writeText: (name: string, text: string) => writeFileSync(join(partial, name), text),
      hash: (name: string) => fileDigest(join(partial, name), buffer),
      size: (name: string) => statSync(join(partial, name)).size,
    });
    const previewTree = site.trees.find((tree: string) => releaseTreeMatches(tree, "🖼️assets"));
    if (!previewTree) throw Error("The authored share image has no release tree");
    for (const root of roots) {
      const tree = site.trees.find((tree: string) => releaseTreeMatches(tree, root));
      if (tree) renameSync(join(partial, root), join(partial, tree.slice(1, -1)));
      else rmSync(join(partial, root), {recursive: true, force: true});
    }
    const html = readFileSync(join(partial, "index.html"), "utf8"), recipe = starting === "owned-bundle" ? ownedBundleStartupV1(html) : starting;
    const published = site.trees.flatMap((tree: string) => files(join(partial, tree.slice(1, -1)))).map((path: string) => relative(partial, path).split(sep).join("/"));
    for (const pattern of recipe) if (!startup(published, [pattern], () => ({})).length) throw Error(`No file of this site matches the start file ${pattern}`);
    const first: {path: string; size: number; wire: number}[] = [];
    for (const {path, file} of startup(published, recipe, (name: string) => ({file: join(partial, name)}))) {
      const size = statSync(file).size;
      let wire = size;
      if (!file.endsWith(".bin")) {
        wire = 0;
        for await (const chunk of compose(createReadStream(file), createGzip({level: 6}))) wire += chunk.length;
      }
      first.push({path, size, wire});
    }
    const index = staticSiteIndex(html, selection, first, site.trees, previewTree + preview);
    writeFileSync(join(partial, "index.html"), index);
    writeFileSync(join(partial, "404.html"), index);
    for (const tree of before?.trees ?? []) if (!site.trees.includes(tree)) cpSync(join(previous!, tree.slice(1, -1)), join(partial, tree.slice(1, -1)), {recursive: true});
    await writeStaticSiteStorageWorker(partial, kept(site, before), index);
    writeFileSync(join(partial, "release.json"), JSON.stringify({trees: site.trees, large: site.large}) + "\n");
    writeFileSync(join(partial, ".nojekyll"), "");
    writeFileSync(join(partial, "CNAME"), selection.host + "\n");
    const findings = [...staticSiteFindings(partial), ...componentFindings(partial)];
    if (findings.length) {
      cleanPartial = false;
      throw Error(`The site cannot be published (kept at ${partial}):\n${findings.join("\n")}`);
    }
    try {
      rmdirSync(folder);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    }
    renameSync(partial, folder);
    cleanPartial = false;
    const all = files(folder);
    return {folder, bytes: all.reduce((sum, path) => sum + statSync(path).size, 0), count: all.length, firstVisit: first.reduce((sum, file) => sum + file.wire, 0)};
  } finally {
    if (cleanPartial) rmSync(partial, {recursive: true, force: true});
  }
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
