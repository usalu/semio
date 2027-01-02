/** 🧪️ The exported folder is complete, answers like a static host and is refused when it refers to another host. */
import {expect, test} from "bun:test";
import {sha256} from "@noble/hashes/sha2.js";
import {relative as portableRelative} from "pathe";
import {existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {get} from "node:http";
import {gzipSync as oneShotGzip} from "node:zlib";
import {gzipSync, gunzipSync} from "fflate";
import {JSDOM} from "jsdom";
import {PNG} from "pngjs";
import {minimatch} from "minimatch";
import Ajv2020 from "ajv/dist/2020";
import {exportStaticSite, ownedBundleStartupV1, serveStaticSite, staticSiteChannelFindings, staticSiteDescriptorFindings, staticSiteFindings, staticSiteSelection, writeStaticSiteStorageWorker} from "../🟦️.ts";
import {release, startup} from "../🗄️browser-storage/release.mjs";
import {fetchFirst, startPage} from "../🗄️browser-storage/page-start.js";
import patterns from "../🗄️browser-storage/startup.json";
import siteTexts from "../🗄️browser-storage/texts.json";
import law from "./🧫️fixtures/🔣️.json";
import exportDestination from "./export-destination.fixture.json";
import startupWire from "./startup-wire.fixture.json";

const descriptorSelection = {variant: law.descriptor.primary, editor: law.descriptor.editor, requiredActions: law.descriptor.required};

const write = (root: string, name: string, bytes: string | Buffer): void => {mkdirSync(dirname(join(root, name)), {recursive: true}); writeFileSync(join(root, name), bytes);};
const descriptorPack = "🛂️.descriptor.semio";
const samplePack = Buffer.from(law.descriptor.packCases[0]!.source!, "base64");

test("release naming hashes large binary files without reading them as text", () => {
  const {bundle, core, corePattern, coreRepeats, script} = law.releaseLayout;
  const binary = Buffer.alloc(corePattern.length * coreRepeats, Buffer.from(corePattern));
  const digest = (value: string | Buffer) => Buffer.from(sha256(Buffer.from(value))).toString("hex").slice(0, 16);
  const files = new Map([[bundle, script]]), binaryDigest = digest(binary);
  const layout = release([bundle, core], {
    readText(name: string) {return files.get(name)!;},
    writeText(name: string, value: string) {files.set(name, value);},
    hash(name: string) {return name === core ? binaryDigest : digest(files.get(name)!);},
    size(name: string) {return name === core ? binary.length : Buffer.byteLength(files.get(name)!);},
  });
  const coreRoot = core.split("/", 1)[0]!, bundleRoot = bundle.split("/", 1)[0]!;
  const cores = `${coreRoot}.${digest(`${core}\0${binaryDigest}`)}`;
  const normalized = script.replace(coreRoot, cores).replace(bundleRoot, `${bundleRoot}.0000000000000000`);
  const bundles = `${bundleRoot}.${digest(`${bundle}\0${digest(normalized)}`)}`;
  const publishedCore = `/${core.replace(coreRoot, cores)}`;
  expect(layout).toEqual({trees: [`/${cores}/`, `/${bundles}/`], large: {[publishedCore]: binaryDigest}});
  expect(files).toEqual(new Map([[bundle, normalized.replace(`${bundleRoot}.0000000000000000`, bundles)]]));
});

/** 📥️ Bytes that arrive before an answer ends or breaks, without the retries of fetch. */
const received = (url: string): Promise<Buffer> => new Promise((resolve, reject) => {
  const signal = AbortSignal.timeout(3000);
  get(url, {agent: false, signal}, response => {
    const chunks: Buffer[] = [];
    const finish = () => signal.aborted ? reject(signal.reason) : resolve(Buffer.concat(chunks));
    response.on("data", chunk => chunks.push(chunk)).on("error", finish).on("close", finish);
  }).on("error", reject);
});

test("export and serve", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    expect(staticSiteFindings(site)).toEqual([]);
    const {server, url} = await serveStaticSite(site);
    try {
      for (const row of law.requests) {
        const response = await fetch(url + row.path);
        expect([row.path, response.status, response.headers.get("content-type")]).toEqual([row.path, row.status, row.type]);
        expect(response.headers.get("cross-origin-embedder-policy")).toBeNull();
      }
      const page = await (await fetch(url)).text();
      expect(page).toContain(law.title);
      expect(page).toContain("/storage-worker.js");
      expect(page).toContain("<html><head>");
      write(distribution, "🧶️bundles/app.js", "export const a = 2;\n");
      const next = join(root, "next");
      await exportStaticSite(distribution, next, "energy", [], site, []);
      const trees = (folder: string): string[] => JSON.parse(readFileSync(join(folder, "release.json"), "utf8")).trees;
      for (const tree of trees(site)) expect(existsSync(join(next, tree.slice(1, -1)))).toBe(true);
      expect(trees(next)).not.toEqual(trees(site));
      const worker = readFileSync(join(site, "storage-worker.js"));
      await fetch(url + "__break?part=storage-worker");
      expect(await received(url + "storage-worker.js")).toEqual(worker.subarray(0, Math.floor(worker.length / 2)));
      const response = await fetch(url + "storage-worker.js");
      expect(response.status).toBe(200);
      expect(Buffer.from(await response.arrayBuffer())).toEqual(worker);
    } finally {server.close();}
    const releasePath = join(site, "release.json"), release = JSON.parse(readFileSync(releasePath, "utf8"));
    release.trees.push(law.missingReleaseTree);
    writeFileSync(releasePath, JSON.stringify(release));
    expect(staticSiteFindings(site)).toContain(`missing release tree ${law.missingReleaseTree}`);
    write(site, law.foreign.file, law.foreign.text);
    expect(staticSiteFindings(site).length).toBeGreaterThan(0);
    await expect(exportStaticSite(distribution, site, "energy", [], undefined, [])).rejects.toThrow("not empty");
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("candidate export keeps unrelated work and refuses a destination that fills during assembly", async () => {
  const root = mkdtempSync(join(tmpdir(), "play-destination-"));
  const distribution = join(root, "d"), site = join(root, "s");
  const {path, text} = exportDestination.sentinel;
  try {
    for (const [file, bytes] of Object.entries(law.distribution)) write(distribution, file, bytes);
    write(site + ".partial", path, text);
    const exportRun = exportStaticSite(distribution, site, "energy", [], undefined, []);
    write(site, path, text);
    await expect(exportRun).rejects.toThrow();
    expect(readFileSync(join(site, path), "utf8")).toBe(text);
    expect(readFileSync(join(site + ".partial", path), "utf8")).toBe(text);
    expect(readdirSync(root).sort()).toEqual(["d", "s", "s.partial"]);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("concurrent candidate exports leave one complete verified destination", async () => {
  const root = mkdtempSync(join(tmpdir(), "play-export-race-"));
  const distribution = join(root, "d"), site = join(root, "s");
  try {
    for (const [file, bytes] of Object.entries(law.distribution)) write(distribution, file, bytes);
    const results = await Promise.allSettled([
      exportStaticSite(distribution, site, "energy", [], undefined, []),
      exportStaticSite(distribution, site, "energy", [], undefined, []),
    ]);
    expect(results.filter(result => result.status === "fulfilled")).toHaveLength(exportDestination.concurrentWinners);
    expect(staticSiteFindings(site)).toEqual([]);
    expect(readdirSync(root).sort()).toEqual(["d", "s"]);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the published classic storage worker registers its lifecycle handlers", async () => {
  const directory = mkdtempSync(join(tmpdir(), "play-worker-"));
  const {window} = new JSDOM("", {runScripts: "outside-only"});
  try {
    await writeStaticSiteStorageWorker(directory, {trees: [], large: {}}, "");
    const events: string[] = [];
    Object.assign(window, {TextEncoder, TextDecoder, addEventListener: (name: string) => events.push(name)});
    window.eval(readFileSync(join(directory, "storage-worker.js"), "utf8"));
    expect(events).toEqual(law.storageWorkerEvents);
    write(directory, "storage-worker.js", law.invalidClassicWorker);
    expect(() => window.eval(law.invalidClassicWorker)).toThrow();
    expect(staticSiteFindings(directory)).toContain("storage-worker.js is not a valid classic script");
  } finally {
    window.close();
    rmSync(directory, {recursive: true, force: true});
  }
});

test("the held-update status follows document saving and clears after activation", async () => {
  for (const language of ["en", "de"] as const) {
    const {window} = new JSDOM("", {url: "https://bem.semio-tech.com/"});
    try {
      const registration = Object.assign(new window.EventTarget(), {waiting: new window.EventTarget() as EventTarget | null});
      const store = Object.assign(new window.EventTarget(), {controller: {}, ready: Promise.resolve(), register: async () => registration});
      Object.defineProperties(window.navigator, {languages: {value: [language]}, serviceWorker: {value: store}});
      await startPage(window, siteTexts.page, () => {}, async () => null);
      const notice = () => window.document.querySelector('[role="status"]');
      expect(notice()?.textContent).toBe(law.heldUpdate[0].messages[language]);
      for (const {blocked, failed, messages} of law.heldUpdate) {
        window.dispatchEvent(new window.CustomEvent("semio:update-protection", {detail: {blocked, failed}}));
        expect(notice()?.textContent).toBe(messages[language]);
      }
      registration.waiting = null;
      store.dispatchEvent(new window.Event("controllerchange"));
      expect(notice()).toBeNull();
    } finally {window.close();}
  }
});

test("controlled navigation serves the worker's own release while an update waits", async () => {
  const directory = mkdtempSync(join(tmpdir(), "play-held-navigation-"));
  const {window} = new JSDOM("", {url: "https://bem.semio-tech.com/", runScripts: "outside-only"});
  try {
    const {controlled, online, previousTree} = law.heldNavigation;
    await writeStaticSiteStorageWorker(directory, {trees: [previousTree], large: {}}, controlled);
    let respond: Promise<Response> | undefined;
    Object.assign(window, {
      TextEncoder, TextDecoder, Response,
      fetch: async () => new Response(online),
      addEventListener: (name: string, handler: (event: unknown) => void) => {
        if (name === "fetch") handler({request: {url: window.location.href, method: "GET", mode: "navigate"}, respondWith: (response: Promise<Response>) => {respond = response;}});
      },
    });
    window.eval(readFileSync(join(directory, "storage-worker.js"), "utf8"));
    expect(await (await respond)?.text()).toBe(controlled);
  } finally {
    window.close();
    rmSync(directory, {recursive: true, force: true});
  }
});

test("the editor waits for a worker that knows its own release", async () => {
  for (const tree of [law.heldNavigation.previousTree, law.heldNavigation.nextTree]) {
    const {window} = new JSDOM("", {url: "https://bem.semio-tech.com/"});
    try {
      let loaded = false, prefetched = false, updates = 0;
      class Channel {
        port1: {onmessage?: (event: {data: string[]}) => void} = {};
        port2 = {send: (data: string[]) => this.port1.onmessage?.({data})};
      }
      const registration = Object.assign(new window.EventTarget(), {waiting: null as EventTarget | null, update: async () => {updates++;}});
      const controller = {postMessage: (_message: string, [reply]: Channel["port2"][]) => reply!.send([tree, "semio.startup-cancel"])};
      const store = Object.assign(new window.EventTarget(), {controller, ready: Promise.resolve(), register: async () => registration});
      Object.assign(window, {MessageChannel: Channel});
      Object.defineProperties(window.navigator, {languages: {value: ["de"]}, serviceWorker: {value: store}});
      await startPage(window, siteTexts.page, () => {loaded = true;}, () => {prefetched = true;}, [law.heldNavigation.nextTree]);
      const compatible = tree === law.heldNavigation.nextTree;
      expect({loaded, prefetched, updates}).toEqual({loaded: compatible, prefetched: compatible, updates: compatible ? 0 : 1});
      expect(window.document.querySelector('[role="status"]')?.textContent).toBe(compatible ? undefined : siteTexts.page.update.connecting.de);
      registration.waiting = new window.EventTarget();
      registration.dispatchEvent(new window.Event("updatefound"));
      expect(window.document.querySelector('[role="status"]')?.textContent).toBe(siteTexts.page.update.unsaved.de);
      if (!compatible) expect(window.document.querySelector('a[href="/semio-documents"]')?.textContent).toBe(siteTexts.page.saved.de);
    } finally {window.close();}
  }
});

test("a partially cached release downloads only the missing startup assets", async () => {
  const directory = mkdtempSync(join(tmpdir(), "play-cache-startup-"));
  const {window} = new JSDOM("<main data-semio-os-ready></main>", {url: "https://bem.semio-tech.com/", runScripts: "outside-only", pretendToBeVisual: true});
  try {
    const {tree, paths, large, stored, downloads} = law.startupCache;
    await writeStaticSiteStorageWorker(directory, {trees: [tree], large}, "");
    const fetched: string[] = [];
    let message: (event: unknown) => void = () => {};
    Object.assign(window, {
      TextEncoder, TextDecoder, MessageChannel,
      caches: {open: async () => ({
        keys: async (key?: string) => {
          const query = key === undefined ? undefined : new URL(key, window.location.href).href;
          return stored.map(path => new URL(path, window.location.href))
            .filter(url => query === undefined || url.href === query).map(url => new Request(url));
        },
      })},
      addEventListener: (name: string, handler: (event: unknown) => void) => {if (name === "message") message = handler;},
      fetch: async (path: string) => {fetched.push(path); return new Response("a");},
    });
    const controller = {postMessage: (data: unknown, ports: MessagePort[]) => message({data, ports, waitUntil: (done: Promise<void>) => {void done;}})};
    Object.defineProperty(window.navigator, "serviceWorker", {value: {controller}});
    window.eval(readFileSync(join(directory, "storage-worker.js"), "utf8"));
    const files = paths.map(path => ({path, size: 1, wire: 1}));
    const finish = await fetchFirst(window, siteTexts.page.loading, ["en"], true, files);
    finish?.();
    expect(fetched).toEqual(downloads);
  } finally {
    window.close();
    rmSync(directory, {recursive: true, force: true});
  }
});

test("the declared startup files are prefetched and deferred files remain available", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-startup-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    const {patterns, eager, deferred, contents} = law.startupSelection;
    for (const file of [eager, deferred]) write(distribution, file, contents);
    const exported = await exportStaticSite(distribution, site, "energy", [], undefined, patterns);
    const release = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
    const bundles = release.trees.find((tree: string) => tree.startsWith("/🧶️bundles."));
    const page = readFileSync(join(site, "index.html"), "utf8");
    expect(exported.firstVisit).toBeGreaterThan(0);
    expect(page).toContain(`${bundles}startup.js`);
    expect(page).not.toContain(`${bundles}optional.js`);
    expect(readFileSync(join(site, bundles.slice(1), "optional.js"), "utf8")).toBe(contents);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("first-visit sizes include a multi-chunk gzip stream and a packed binary once", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-wire-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    const {textPath, binaryPath, textUnit, repetitions, binaryText, textBytes, binaryBytes, textSha256} = startupWire;
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    const text = textUnit.repeat(repetitions);
    const packed = oneShotGzip(text, {level: 6}), gzipBytes = packed.length;
    expect(Buffer.from(sha256(gunzipSync(packed))).toString("hex")).toBe(textSha256);
    write(distribution, textPath, text);
    write(distribution, binaryPath, binaryText);
    const exported = await exportStaticSite(distribution, site, "energy", [], undefined, ["🧶️bundles.*/startup-wire.js", "🧶️bundles.*/startup-wire.bin", "🧶️bundles.*/startup-wire.*"]);
    const html = readFileSync(join(site, "index.html"), "utf8");
    expect(exported.firstVisit).toBe(gzipBytes + binaryBytes);
    expect(html).toContain(`"size":${textBytes},"wire":${gzipBytes}`);
    expect(html).toContain(`"size":${binaryBytes},"wire":${binaryBytes}`);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("startup orders patterns without charging for an overlapping match twice", () => {
  const {patterns, files, order} = law.startupOrder;
  const oracle = [...new Set(patterns.flatMap(pattern => files.filter(name => minimatch(name, pattern)).sort()))];
  const calls: string[] = [];
  const selected = startup(files, patterns, (name: string) => {calls.push(name); const size = Buffer.byteLength(name); return {size, wire: size};});
  expect(oracle).toEqual(order);
  expect(calls).toEqual(oracle);
  expect(selected).toEqual(oracle.map(name => ({path: `/${name}`, size: Buffer.byteLength(name), wire: Buffer.byteLength(name)})));
});

test("the exported share card points to the immutable authored image", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-share-")), distribution = join(root, "dist"), site = join(root, "site");
  const fixture = law.sharePreview;
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    const {window} = new JSDOM(readFileSync(join(site, "index.html"), "utf8"));
    try {
      const meta = (property: string) => window.document.querySelector(`meta[property="${property}"]`)?.getAttribute("content");
      const image = new URL(meta("og:image")!);
      expect(image.host).toBe(fixture.host);
      const path = decodeURIComponent(image.pathname);
      expect(path.endsWith(fixture.suffix)).toBe(true);
      const {trees} = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
      expect(trees.some((tree: string) => path.startsWith(tree))).toBe(true);
      const {width, height} = PNG.sync.read(readFileSync(join(site, path.slice(1))));
      expect([width, height]).toEqual([fixture.width, fixture.height]);
      expect([Number(meta("og:image:width")), Number(meta("og:image:height"))]).toEqual([width, height]);
      expect(meta("og:type")).toBe("website");
    } finally {window.close();}
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the owned bundle startup uses the generated HTML's exact asset names", async () => {
  const {html, backbone, component, rejected, runtimeFiles, deferred} = law.ownedBundleStartup;
  const root = mkdtempSync(join(tmpdir(), "static-site-owned-bundle-")), distribution = join(root, "dist"), site = join(root, "site");
  const {window} = new JSDOM(html);
  try {
    const declared = [...window.document.querySelectorAll('script[type="module"],link[rel="stylesheet"],link[rel="modulepreload"]')]
      .map(node => decodeURIComponent((node.getAttribute("src") ?? node.getAttribute("href"))!).slice(1)).sort();
    const selected = ownedBundleStartupV1(html);
    expect(selected.filter(path => !path.includes("*")).sort()).toEqual(declared);
    expect(selected).toContain(backbone);
    expect(selected).toContain(component);
    expect(selected.some(path => path.includes("katex-"))).toBe(false);
    expect(() => ownedBundleStartupV1(html.replace("</head>", `<link rel="stylesheet" href="${rejected}"></head>`))).toThrow("outside the published bundle");
    const raw = (path: string) => path.replaceAll("🧶️bundles.0123456789abcdef", "🧶️bundles");
    write(distribution, "index.html", raw(html));
    for (const file of [...declared.map(raw), ...runtimeFiles, deferred]) write(distribution, file, "\n");
    const core = join(distribution, "🔌️plugin-modules/🔋️energy/energy_component.core.wasm.gz.bin");
    writeFileSync(core, gzipSync(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0])));
    await exportStaticSite(distribution, site, "energy", [], undefined, "owned-bundle");
    expect(staticSiteFindings(site)).toEqual([]);
    const published = readFileSync(join(site, "index.html"), "utf8");
    const {trees} = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
    const bundle = trees.find((tree: string) => tree.startsWith("/🧶️bundles."));
    for (const path of declared) expect(published).toContain(bundle + path.split("/").slice(1).join("/"));
    expect(published).not.toContain('rel="modulepreload"');
    expect(published).not.toContain("renderer-hidden.js");
    expect(existsSync(join(site, bundle.slice(1), deferred.split("/").slice(1).join("/")))).toBe(true);
  } finally {window.close();rmSync(root, {recursive: true, force: true});}
});

test("the site scrubs Windows paths in text, strings and file URLs", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-paths-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    const {source, name, module, expected} = law.sourcePaths;
    const literal = (text: string): string[] => JSON.parse(text.slice(text.indexOf("["), text.lastIndexOf("]") + 1));
    const reference = literal(module).map(path => portableRelative(source, path.startsWith("file:") ? decodeURIComponent(new URL(path).pathname).slice(1) : path));
    expect(reference).toEqual(expected);
    write(distribution, name, module);
    await exportStaticSite(distribution, site, "energy", [source], undefined, []);
    const {trees} = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
    const bundles = trees.find((tree: string) => tree.startsWith("/🧶️bundles."));
    const built = readFileSync(join(site, bundles.slice(1), name.split("/").at(-1)!), "utf8");
    expect(literal(built)).toEqual(reference);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the exporter retains the typesetting font for raw and precompressed cores", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-fonts-"));
  const fixture = law.typesettingCore, fonts = "🪞️vendor/🔤️guestslim-typst-fonts.bin", plugin = "🔌️plugin-modules";
  try {
    for (const encoding of fixture.encodings) for (const {marker, retainsFont} of fixture.cases) {
      const distribution = join(root, encoding, marker, "dist"), site = join(root, encoding, marker, "site");
      for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
      const core = `${"a".repeat(fixture.prefixBytes)}${marker}`;
      const coreFile = `${plugin}/example/example.core.wasm`, compressed = encoding === "gzip";
      if (compressed) {
        mkdirSync(join(distribution, plugin, "example"), {recursive: true});
        writeFileSync(join(distribution, coreFile + ".gz.bin"), gzipSync(Buffer.from(core)));
      } else write(distribution, coreFile, core);
      write(distribution, `${plugin}/example/example.js`, compressed ? fixture.loader.replace(".core.wasm", ".core.wasm.gz.bin") : fixture.loader);
      write(distribution, `${plugin}/${fonts}`, fixture.font);
      await exportStaticSite(distribution, site, "energy", [], undefined, []);
      const {trees} = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
      const tree = join(site, trees.find((tree: string) => tree.startsWith(`/${plugin}.`)).slice(1));
      const unpacked = Buffer.from(gunzipSync(readFileSync(join(tree, "example/example.core.wasm.gz.bin"))));
      expect(unpacked.toString()).toBe(core);
      expect(existsSync(join(tree, "example/example.core.wasm"))).toBe(false);
      expect(unpacked.includes("typst")).toBe(retainsFont);
      expect(readFileSync(join(tree, fonts)).equals(Buffer.from(fixture.font))).toBe(retainsFont);
    }
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the Energy startup prefetch leaves the optional weather engine to its activation", () => {
  const {energy, weather, weatherDescriptor} = law.weatherStartup;
  const chosen = startup([energy, weather, weatherDescriptor], patterns, () => ({})).map((row: {path: string}) => row.path);
  expect(chosen).toEqual([`/${energy}`]);
});

test("an interface and a component of different app channel versions are refused", () => {
  for (const row of law.channel.cases) {
    const root = mkdtempSync(join(tmpdir(), "static-site-channel-"));
    try {
      write(join(root, "source"), "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts", law.channel.constant);
      mkdirSync(join(root, "bundle"));
      for (const [name, value] of Object.entries(row.descriptors)) write(join(root, "bundle"), name, JSON.stringify(value));
      expect([row.name, staticSiteChannelFindings(join(root, "bundle"), join(root, "source")).length > 0]).toEqual([row.name, row.refused]);
    } finally {rmSync(root, {recursive: true, force: true});}
  }
});

test("the release digest identifies the staged bytes before publication", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-digest-"));
  const site = join(root, "site"), distribution = join(root, "dist");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    const example = law.releaseDigest;
    write(distribution, `🔌️plugin-modules/${example.file}`, example.original);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    const releasePath = join(site, "release.json"), release = JSON.parse(readFileSync(releasePath, "utf8"));
    const path = release.trees[0] + example.file;
    const digest = sha256(new TextEncoder().encode(example.original));
    expect(Buffer.from(digest.subarray(0, 8)).toString("hex")).toBe(example.digest);
    release.large[path] = example.digest;
    writeFileSync(releasePath, JSON.stringify(release));
    write(site, path.slice(1), example.original);
    expect(staticSiteFindings(site)).toEqual([]);
    write(site, path.slice(1), example.altered);
    expect(staticSiteFindings(site)).toContain(`release digest mismatch ${path}`);
    release.large[path] = example.malformed;
    writeFileSync(releasePath, JSON.stringify(release));
    expect(staticSiteFindings(site)).toContain(`invalid release digest ${path}`);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the release tree identifies a missing small browser module", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-small-file-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    const {trees, large} = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
    const bundles = trees.find((tree: string) => tree.startsWith("/🧶️bundles."));
    const path = `${bundles}${law.releaseDigest.smallBrowserModule}`;
    expect(large[path]).toBeUndefined();
    rmSync(join(site, path.slice(1)));
    expect(staticSiteFindings(site)).toContain(`release tree digest mismatch ${bundles}`);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the release manifest covers the entry tree and its large files", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-release-coverage-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    const example = law.releaseDigest.largeFile, body = example.text.repeat(example.repeat);
    write(distribution, example.path, body);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    const releasePath = join(site, "release.json"), release = JSON.parse(readFileSync(releasePath, "utf8"));
    const entry = release.trees.find((tree: string) => tree.startsWith("/🧶️bundles."));
    const path = Object.keys(release.large).find(path => path.endsWith(`/${example.path.split("/").at(-1)}`))!;
    expect(release.large[path]).toBe(Buffer.from(sha256(new TextEncoder().encode(body)).subarray(0, 8)).toString("hex"));
    writeFileSync(releasePath, JSON.stringify({...release, trees: release.trees.filter((tree: string) => tree !== entry)}));
    const withoutEntry = staticSiteFindings(site);
    delete release.large[path];
    writeFileSync(releasePath, JSON.stringify(release));
    expect({withoutEntry, withoutLarge: staticSiteFindings(site)}).toEqual({withoutEntry: [`unlisted release entry ${entry}app.js`], withoutLarge: [`missing release digest ${path}`]});
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("a site with another descriptor than its component's, or one lacking an action, is refused", () => {
  const member = (name: string, value: object) => ({type: "object", properties: {[name]: value}, required: [name]});
  const contains = (value: object) => ({type: "array", contains: value});
  const editorId = member("id", {const: descriptorSelection.editor});
  const editor = {allOf: [editorId, member("role", {const: "editor"})]};
  const apps = member("apps", {allOf: [{...contains(editorId), maxContains: 1}, contains(editor)]});
  const required = descriptorSelection.requiredActions.map(id => {
    const verbs = contains(member("id", {const: id}));
    const own = {anyOf: [member("actions", verbs), member("commands", verbs), member("modes", contains(member("commands", verbs))), member("windowKinds", contains(member("actions", verbs)))]};
    const shared = {allOf: [member("appIds", contains({const: descriptorSelection.editor})), member("actions", verbs)]};
    return {anyOf: [member("apps", contains({allOf: [editor, own]})), member("actionSets", contains(shared))]};
  });
  const validate = new Ajv2020().compile(member("manifest", {allOf: [apps, ...required]}));
  for (const row of law.descriptor.cases) {
    const checksum = (source: string) => Buffer.from(sha256(Buffer.from(source))).toString("hex");
    const oracleRefused = row.site === null || checksum(row.component) !== checksum(row.site) || !validate(JSON.parse(row.site));
    expect([row.name, oracleRefused]).toEqual([row.name, row.refused]);
    const root = mkdtempSync(join(tmpdir(), "static-site-descriptor-"));
    try {
      write(join(root, "component"), "🔣️.json", row.component);
      write(join(root, "component"), descriptorPack, samplePack);
      mkdirSync(join(root, "bundle"));
      if (row.site !== null) {
        write(join(root, "bundle"), "🔌️plugin-modules/🏬️energy/🔣️.json", row.site);
        write(join(root, "bundle"), `🔌️plugin-modules/🏬️energy/${descriptorPack}`, samplePack);
      }
      expect([row.name, staticSiteDescriptorFindings(join(root, "bundle"), [join(root, "component")], descriptorSelection).length > 0]).toEqual([row.name, row.refused]);
    } finally {rmSync(root, {recursive: true, force: true});}
  }
});

test("an exported component requires both copies of the exact Pack descriptor", () => {
  const {cases, packCases} = law.descriptor;
  for (const row of packCases) {
    const root = mkdtempSync(join(tmpdir(), "static-site-paired-descriptor-"));
    const component = join(root, "component"), bundle = join(root, "bundle"), published = join(bundle, "🔌️plugin-modules/🔋️energy");
    try {
      write(component, "🔣️.json", cases[0].component);
      write(published, "🔣️.json", cases[0].component);
      if (row.source !== null) write(component, descriptorPack, Buffer.from(row.source, "base64"));
      if (row.published !== null) write(published, descriptorPack, Buffer.from(row.published, "base64"));
      const digest = (folder: string) => Buffer.from(sha256(readFileSync(join(folder, descriptorPack)))).toString("hex");
      const matches = Boolean(row.source && row.published && digest(component) === digest(published));
      expect(matches).toBe(!row.refused);
      expect(staticSiteDescriptorFindings(bundle, [component], descriptorSelection).length > 0).toBe(row.refused);
    } finally {rmSync(root, {recursive: true, force: true});}
  }
});

const outputRemoval = {
  id: "RemoveOutputVariable",
  args: [
    {id: "name", required: true, schema: {kind: "string"}},
    {id: "key", required: true, schema: {kind: "string"}},
    {id: "reportingFrequency", required: true, schema: {kind: "string",
      options: ["Timestep", "Hourly", "Daily", "Monthly", "RunPeriod"].map(value => ({value}))}},
  ],
};

test("matching descriptor copies still require the complete Energy output removal identity", () => {
  const selection = staticSiteSelection("energy");
  const field = (id: string, values?: string[]) => ({
    type: "object",
    required: ["id", "required", "schema"],
    properties: {
      id: {const: id}, required: {const: true}, nullable: {const: false},
      schema: {type: "object", required: values ? ["kind", "options"] : ["kind"], properties: {
        kind: {const: "string"},
        ...(values ? {options: {type: "array", minItems: values.length, maxItems: values.length, allOf: values.map(value => ({
          contains: {type: "object", required: ["value"], properties: {value: {const: value}}},
        }))}} : {}),
      }},
    },
  });
  const expected = new Ajv2020().compile({type: "array", allOf: [
    {contains: field("name"), maxContains: 1},
    {contains: field("key"), maxContains: 1},
    {contains: field("reportingFrequency", ["Timestep", "Hourly", "Daily", "Monthly", "RunPeriod"]), maxContains: 1},
  ]});
  const root = mkdtempSync(join(tmpdir(), "static-site-output-identity-"));
  const component = join(root, "component"), bundle = join(root, "bundle");
  const published = join(bundle, "🔌️plugin-modules/🔋️energy");
  try {
    write(component, descriptorPack, samplePack);
    write(published, descriptorPack, samplePack);
    const [name, key, cadence] = outputRemoval.args;
    const cases = [
      {args: outputRemoval.args, valid: true},
      {args: [name, key], valid: false},
      {args: [name, key, {...cadence, required: false}], valid: false},
      {args: [name, key, {...cadence, nullable: true}], valid: false},
      {args: [name, key, {...cadence, schema: {kind: "string", options: [{value: "Hourly"}]}}], valid: false},
      {args: [...outputRemoval.args, cadence], valid: false},
    ];
    for (const {args, valid} of cases) {
      expect(expected(args)).toBe(valid);
      const descriptor = JSON.stringify({
        manifest: {pluginId: selection.variant, apps: [{id: selection.editor, role: "editor",
          actions: [...selection.requiredActions.map(id => ({id})), {...outputRemoval, args}]}]},
        executionProtocol: {appChannelVersion: 29},
      });
      write(component, "🔣️.json", descriptor);
      write(published, "🔣️.json", descriptor);
      const issues = staticSiteDescriptorFindings(bundle, [component], selection);
      expect(issues.length === 0).toBe(valid);
      if (!valid) expect(issues.join(" ")).toContain("RemoveOutputVariable");
    }
  } finally { rmSync(root, {recursive: true, force: true}); }
});

test("the final export refuses a descriptor changed by source path scrubbing", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-preserved-descriptor-"));
  const bundle = join(root, "bundle"), component = join(root, "component"), site = join(root, "site");
  const source = law.sourcePaths.source, folder = "🔌️plugin-modules/🔋️energy", selection = staticSiteSelection("energy");
  const json = JSON.stringify({
    manifest: {pluginId: law.descriptor.primary, apps: [{id: selection.editor, role: "editor", actions: [...selection.requiredActions.map(id => ({id})), outputRemoval]}]},
    executionProtocol: {appChannelVersion: 26},
    source: source.replaceAll("\\", "/") + "/fixture.ts",
  });
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(bundle, name, text);
    write(component, "🔣️.json", json);
    write(bundle, `${folder}/🔣️.json`, json);
    write(component, descriptorPack, samplePack);
    write(bundle, `${folder}/${descriptorPack}`, samplePack);
    expect(staticSiteDescriptorFindings(bundle, [component], selection)).toEqual([]);
    await expect(exportStaticSite(bundle, site, "energy", [source], undefined, [], undefined, [component])).rejects.toThrow("is not the component's own");
    expect(existsSync(site)).toBe(false);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("each shipped component must have its own matching descriptor", () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-descriptors-"));
  try {
    const {cases, weather} = law.descriptor;
    const bundle = join(root, "bundle"), energySource = join(root, "energy"), weatherSource = join(root, "weather");
    const energyName = "🔌️plugin-modules/🔋️energy/🔣️.json", weatherName = "🔌️plugin-modules/🔢️binary/🔣️.json";
    write(energySource, "🔣️.json", cases[0].component);
    write(weatherSource, "🔣️.json", JSON.stringify(weather));
    write(bundle, energyName, cases[0].component);
    write(bundle, weatherName, JSON.stringify(weather));
    for (const folder of [energySource, weatherSource, dirname(join(bundle, energyName)), dirname(join(bundle, weatherName))]) write(folder, descriptorPack, samplePack);
    expect(staticSiteDescriptorFindings(bundle, [energySource, weatherSource], descriptorSelection)).toEqual([]);
    expect(staticSiteDescriptorFindings(bundle, [energySource], descriptorSelection)).toContain(`no descriptor source for ${weather.manifest.pluginId}`);
    write(bundle, weatherName, JSON.stringify({...weather, packageId: "semio:other"}));
    expect(staticSiteDescriptorFindings(bundle, [energySource, weatherSource], descriptorSelection)).toContain(`${weatherName} is not the component's own`);
    rmSync(join(bundle, weatherName));
    expect(staticSiteDescriptorFindings(bundle, [energySource, weatherSource], descriptorSelection)).toContain(`missing component descriptor ${weather.manifest.pluginId}`);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("an installed release verifies active descriptors without reopening previous release contracts", () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-active-descriptors-"));
  try {
    const {cases, activeTree, previousTree, previousChannelVersion} = law.descriptor;
    const site = join(root, "site"), component = join(root, "component"), interfaceSource = join(root, "source"), active = cases[0].component;
    const previous = {...JSON.parse(active), executionProtocol: {appChannelVersion: previousChannelVersion}};
    write(component, "🔣️.json", active);
    write(component, descriptorPack, samplePack);
    write(interfaceSource, "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts", law.channel.constant);
    write(site, "release.json", JSON.stringify({trees: [activeTree]}));
    write(site, `${activeTree.slice(1)}🔋️energy/🔣️.json`, active);
    write(site, `${activeTree.slice(1)}🔋️energy/${descriptorPack}`, samplePack);
    write(site, `${previousTree.slice(1)}🔋️energy/🔣️.json`, JSON.stringify(previous));
    expect(staticSiteDescriptorFindings(site, [component], descriptorSelection)).toEqual([]);
    expect(staticSiteChannelFindings(site, interfaceSource)).toEqual([]);
  } finally {rmSync(root, {recursive: true, force: true});}
});
