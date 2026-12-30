/** 🧪️ semio Norms: publication check, browser gate, module download and assembly against language-agnostic fixtures, validated with Ajv. */
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { brotliCompressSync, gunzipSync } from "node:zlib";
import sharp from "sharp";
import { describe, expect, it, vi } from "vitest";
import "./hub-notices.test.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import taglines from "./🧫️fixtures/taglines.json";
import playCatalog from "../../🎡️play/🔨️modules/🧩️runtime/🔣️.json";
import catalogOrder from "./🧫️fixtures/catalog-order.json";
import managedBrowser from "./🧫️fixtures/managed-browser.json";
import publication from "./🧫️fixtures/publication.json";
import posters from "./🧫️fixtures/posters.json";
import socialPreview from "./🧫️fixtures/social-preview.json";
import schema from "../🧬️schema/🔣️.json";
import { normsSiteFindings, NORMS_SITE_POLICY } from "../🔨️modules/🔍️site-check/🟦️.ts";
import { normsGateVerdict, showNormsGateNotice } from "../🔨️modules/🚪️gate/🟦️.ts";
import { createTransientCoreCacheV1 } from "../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/📥️transient/🟦️.ts";
import { downloadNormsCores, normsDownloadPercent } from "../🔨️modules/⏳️core-download/🟦️.ts";
import { captureBrowserReceiptV1 } from "../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import { assembleNormsSite, normsSiteModules, verifyNormsModuleRoot } from "../🔨️modules/📦️assembly/🟦️.ts";
import { normsPageHtml } from "../🔨️modules/🖼️preview/🟦️.ts";
import { NORMS_START_STYLES, NORMS_START_TEXTS, normsStartState, showNormsStartFailure } from "../🔨️modules/🚨️start-failure/🟦️.ts";
import { normsCrateNotices, normsFontNames, normsLicenceClass, normsNoticesText, normsNpmNotices } from "../🔨️modules/⚖️licences/🟦️.ts";
import { NORMS_LIFECYCLE, normsAppCount, normsIntroduction, normsTagline } from "../🪧️brand.ts";
import { panesOverBudget } from "../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🥞️layered-overview-geometry/🟦️.ts";
import lifecycle from "./🧫️fixtures/🧠️lifecycle/🔣️.json";
import { NORMS_NOTICE, normsLegalLinks } from "../🔨️modules/📰️notice/🟦️.ts";

function directory(files: Record<string, string | Uint8Array>): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "norms-")));
  for (const [name, content] of Object.entries(files)) {
    mkdirSync(dirname(join(root, name)), { recursive: true });
    writeFileSync(join(root, name), content);
  }
  return root;
}
const catalog = new Ajv().compile({ ...schema, $ref: "#/definitions/Catalog" });

describe("semio Norms", () => {
  it("localizes every standards card while preserving the English catalog", () => {
    const panes = playCatalog.groups.find((group) => group.id === "standards")!.panes;
    expect(panes.map((pane) => pane.variant).sort()).toEqual(Object.keys(taglines).sort());
    for (const pane of panes) {
      expect(normsTagline(pane.variant, pane.tagline, "en")).toBe(pane.tagline);
      expect(normsTagline(pane.variant, pane.tagline, "de")).toBe(taglines[pane.variant as keyof typeof taglines]);
    }
  });
  it("ships a compact and decodable poster for every norm", async () => {
    const root = join(import.meta.dirname, "../🔨️modules/🖼️preview/🖼️images");
    const encodings = await Promise.all(posters.variants.map(async (variant) => {
      const bytes = readFileSync(join(root, `${variant}.webp`));
      const image = await sharp(bytes).metadata();
      expect(image).toMatchObject({ format: "webp", width: posters.width, height: posters.height });
      return bytes.length;
    }));
    expect(encodings.reduce((total, size) => total + size, 0)).toBeLessThan(posters.maxTotalBytes);
  });

  it("publishes the canonical address and share card before JavaScript runs", () => {
    const { window } = new JSDOM(normsPageHtml("<!doctype html><html><head><title>Norms</title></head><body></body></html>"));
    const tags = Object.fromEntries([...window.document.head.querySelectorAll("meta, link[rel=canonical]")].map((node) => [
      node.getAttribute("property") ?? node.getAttribute("name") ?? node.getAttribute("rel"),
      node.getAttribute("content") ?? node.getAttribute("href"),
    ]));
    expect(tags).toMatchObject({
      canonical: socialPreview.origin,
      "og:url": socialPreview.origin,
      "og:title": socialPreview.title,
      "og:image": socialPreview.image,
      "og:image:width": socialPreview.width,
      "og:image:height": socialPreview.height,
      "twitter:card": "summary_large_image",
    });
    expect(tags["og:description"]).toBe(tags.description);
    expect(tags["og:image:alt"]).toBeTruthy();
    window.close();
    const fallback = new JSDOM(normsPageHtml("<html><head></head><body></body></html>", true));
    expect(fallback.window.document.head.querySelector("meta[name=robots]")?.getAttribute("content")).toBe("noindex");
    fallback.window.close();
  });
  it("resolves the generated favicons from a nested Pages fallback", () => {
    const { route, icons } = socialPreview.fallback;
    const links = icons.map((icon) => `<link rel="icon" href="./${icon}" />`).join("");
    const markup = `<html><head>${links}</head><body></body></html>`;
    const { window } = new JSDOM(normsPageHtml(markup, true), { url: new URL(route, socialPreview.origin).href });
    expect([...window.document.querySelectorAll<HTMLLinkElement>("link[rel=icon]")].map((link) => link.href)).toEqual(
      icons.map((icon) => new URL(icon, socialPreview.origin).href),
    );
    window.close();
  });
  it.each(lifecycle)("keeps one pristine norm mounted after visiting $visited with edits in $edited", ({ visited, opened, edited, released }) => {
    expect(panesOverBudget(visited, new Set([opened, ...edited]), NORMS_LIFECYCLE.budget)).toEqual(released);
  });

  it.each(fixture.sites)("finds exactly the faults of a $name site", (row) => {
    const sizes = Object.entries((row as { sizes?: Record<string, number> }).sizes ?? {}).map(([name, bytes]) => [name, new Uint8Array(bytes)]);
    const root = directory({ ...(row.files as Record<string, string>), ...Object.fromEntries(sizes) });
    try { expect(normsSiteFindings(root, fixture.limits)).toEqual(row.findings); } finally { rmSync(root, { recursive: true, force: true }); }
  });

  it("publishes under the limits of a static host", () => {
    expect(NORMS_SITE_POLICY.fileLimitBytes).toBeLessThanOrEqual(100 * 1000 * 1000);
    expect(NORMS_SITE_POLICY.siteLimitBytes).toBeLessThanOrEqual(1000 ** 3);
  });

  it.each(fixture.gate)("answers $verdict", (row) => expect(normsGateVerdict(row.probe)).toBe(row.verdict));

  it("announces one bilingual memory warning with one keyboard-operable action", async () => {
    const { window } = new JSDOM("<main id='root'></main>");
    const root = window.document.getElementById("root")!;
    const continuation = showNormsGateNotice(root, "low-memory");
    const heading = root.querySelectorAll("h1");
    const buttons = root.querySelectorAll("button");
    expect(heading).toHaveLength(1);
    expect(buttons).toHaveLength(1);
    expect([...heading[0]!.querySelectorAll("[lang]")].map((node) => node.getAttribute("lang"))).toEqual(["en", "de"]);
    buttons[0]!.click();
    await continuation;
    window.close();
  });

  it.each(fixture.starts)("reads a start as $state", (row) => expect(normsStartState(row.observed)).toBe(row.state));

  it("says a failed start in every language, centred, with a button that tries again", () => {
    type Node = { tag: string; children: Node[]; attributes: Record<string, string>; listeners: Record<string, () => void>; lang?: string; type?: string; textContent?: string; ownerDocument: unknown; appendChild: (child: Node) => Node; setAttribute: (name: string, value: string) => void; addEventListener: (name: string, listener: () => void) => void };
    const document = { createElement: (tag: string): Node => ({ tag, children: [], attributes: {}, listeners: {}, ownerDocument: document, appendChild(child) { this.children.push(child); return child; }, setAttribute(name, value) { this.attributes[name] = value; }, addEventListener(name, listener) { this.listeners[name] = listener; } }) };
    let retried = 0;
    const page = showNormsStartFailure(document.createElement("div") as unknown as HTMLElement, () => { retried += 1; }) as unknown as Node;
    expect(page.attributes.role).toBe("alert");
    expect(page.attributes.style).toBe(NORMS_START_STYLES.page);
    expect(page.children.map((section) => [section.lang, section.children[0]!.textContent, section.children[1]!.textContent])).toEqual(NORMS_START_TEXTS.map((text) => [text.lang, text.title, text.action]));
    for (const section of page.children) {
      expect(section.children[1]!.tag).toBe("button");
      expect(section.children[1]!.attributes.style).toBe(NORMS_START_STYLES.button);
      section.children[1]!.listeners.click!();
    }
    expect(retried).toBe(NORMS_START_TEXTS.length);
  });

  it.each(fixture.legal)("links what the configuration holds: $name", (row) => {
    if (row.configuration) expect(new Ajv().compile({ ...schema, $ref: "#/definitions/SiteConfiguration" })(row.configuration)).toBe(true);
    expect(normsLegalLinks(row.configuration, row.locale as "en" | "de")).toEqual(row.links);
  });

  it.each(["en", "de"] as const)("ends the welcome tour with the notice in %s", (locale) => expect(normsIntroduction(locale).steps.at(-1)!.body).toBe(NORMS_NOTICE[locale]));

  it.each(fixture.licenceClasses)("classes $expression as $class", (row) => expect(normsLicenceClass(row.expression)).toBe(row.class));

  it("collects the notices of bundled packages and linked crates, grouped by identical text", () => {
    const root = directory(fixture.notices.files);
    try {
      const npm = normsNpmNotices(fixture.notices.modules.map((id) => join(root, id)));
      const metadata = { ...fixture.notices.metadata, packages: fixture.notices.metadata.packages.map((entry) => ({ ...entry, manifest_path: join(root, entry.manifest_path) })) };
      const rendered = normsNoticesText([...npm, ...normsCrateNotices(metadata, ["app"])]);
      expect(rendered.withoutText).toEqual(fixture.notices.withoutText);
      expect(rendered.flagged).toEqual(fixture.notices.flagged);
      for (const line of fixture.notices.lines) expect(rendered.text).toContain(line);
      for (const name of fixture.notices.absent) expect(rendered.text).not.toContain(name);
      expect(rendered.text.split("Permission is granted.").length - 1).toBe(1);
      expect(rendered.text).not.toContain(root);
    } finally { rmSync(root, { recursive: true, force: true }); }
  });

  it.each(["ttf", "woff2"] as const)("reads the names a %s font declares", (kind) => {
    const entries = Object.entries(fixture.font.names), strings = entries.map(([, value]) => Buffer.from(value, "utf16le").swap16());
    const header = Buffer.alloc(6 + 12 * entries.length);
    header.writeUInt16BE(entries.length, 2);
    header.writeUInt16BE(header.length, 4);
    entries.forEach(([id], index) => [3, 1, 0x409, Number(id), strings[index]!.length, strings.slice(0, index).reduce((sum, part) => sum + part.length, 0)].forEach((value, field) => header.writeUInt16BE(value, 6 + 12 * index + 2 * field)));
    const table = Buffer.concat([header, ...strings]);
    let font: Buffer;
    if (kind === "ttf") {
      const head = Buffer.alloc(28);
      head.writeUInt32BE(0x00010000, 0);
      head.writeUInt16BE(1, 4);
      head.write("name", 12);
      head.writeUInt32BE(28, 20);
      head.writeUInt32BE(table.length, 24);
      font = Buffer.concat([head, table]);
    } else {
      const body = brotliCompressSync(table), head = Buffer.alloc(48), size = [table.length >> 7 | 128, table.length & 127];
      head.write("wOF2", 0);
      head.writeUInt16BE(1, 12);
      head.writeUInt32BE(body.length, 20);
      font = Buffer.concat([head, Buffer.from([5, ...size]), body]);
    }
    expect(normsFontNames(font)).toEqual(fixture.font.names);
  });

  it.each(fixture.counts)("counts $text", (row) => expect(normsAppCount(row.locale as "en" | "de", row.count)).toBe(row.text));

  it("reports the received bytes of exactly the module it boots", async () => {
    const bytes: Record<string, number> = { "a.wasm.gz.bin": 3, "b.wasm.gz.bin": 5 };
    const queries: string[] = [];
    const request = (async (url: URL) => {
      queries.push(url.search);
      return new Response(url.pathname.endsWith(".json") ? JSON.stringify(fixture.download.catalog) : new Uint8Array(bytes[url.pathname.split("/").at(-1)!]!));
    }) as typeof fetch;
    const seen: number[] = [];
    await downloadNormsCores("https://norms.semio-tech.com/", ["norm-energy"], new AbortController().signal, (state) => seen.push(normsDownloadPercent(state)), request, fixture.download.bootVersion);
    expect(seen).toEqual(fixture.download.percentages);
    expect(queries).toEqual(fixture.download.queries);
    await expect(downloadNormsCores("https://norms.semio-tech.com/", ["norm"], new AbortController().signal, () => {}, request)).rejects.toThrow("norm");
  });

  it("shares a streamed versioned gzip transfer with the worker and rejects other keys", async () => {
    const entries = new Map<string, Response>();
    const cache = { async put(key: string, value: Response) { const bytes = await value.arrayBuffer(); entries.set(key, new Response(bytes, { headers: value.headers })); }, async match(key: string | Request) { return entries.get(typeof key === "string" ? key : key.url)?.clone(); }, async delete(key: string | Request) { return entries.delete(typeof key === "string" ? key : key.url); }, async keys() { return [...entries.keys()].map((key) => new Request(key)); } };
    const storage = { open: async () => cache } as unknown as CacheStorage;
    const origin = "https://norms.semio-tech.com", url = `${origin}/core.wasm.gz.bin?v=42`, bytes = new Uint8Array([31, 139, 8, 1]);
    const transfer = createTransientCoreCacheV1(origin, storage), progress: number[] = [];
    expect(await transfer.write(url, new Response(bytes), new AbortController().signal, (count) => progress.push(count))).toBe(true);
    expect(progress.reduce((a, b) => a + b, 0)).toBe(bytes.length);
    const worker = createTransientCoreCacheV1(origin, storage), hit = await worker.read(url);
    expect([...new Uint8Array(await hit!.arrayBuffer())]).toEqual([...bytes]);
    expect(await worker.read(url.replace("v=42", "v=43"))).toBeUndefined();
    expect(await worker.read(url.replace(origin, "https://elsewhere.test"))).toBeUndefined();
    expect(await worker.read(`${origin}/other.js?v=42`)).toBeUndefined();
    const entry = entries.get(url)!;
    entries.set(url, new Response(entry.body, { headers: { "x-semio-expires": "1" } }));
    expect(await worker.read(url)).toBeUndefined();
    expect(entries.size).toBe(0);
  });

  it("allows a long transfer while chunks continue and stops a stalled transfer", async () => {
    vi.useFakeTimers();
    try {
      let controller!: ReadableStreamDefaultController<Uint8Array>;
      const cache = { keys: async () => [], put: async (_key: string, value: Response) => { await value.arrayBuffer(); } };
      const storage = { open: async () => cache } as unknown as CacheStorage;
      const transfer = createTransientCoreCacheV1("https://example.test", storage);
      const stream = new ReadableStream<Uint8Array>({ start(value) { controller = value; } });
      const writing = transfer.write("https://example.test/core.wasm.gz.bin?v=1", new Response(stream), new AbortController().signal, () => {});
      await vi.advanceTimersByTimeAsync(0);
      for (let i = 0; i < 3; i++) { controller.enqueue(new Uint8Array([i])); await vi.advanceTimersByTimeAsync(29_000); }
      controller.close();
      expect(await writing).toBe(true);
      const stalled = transfer.write("https://example.test/other.wasm.gz.bin?v=1", new Response(new ReadableStream()), new AbortController().signal, () => {});
      await vi.advanceTimersByTimeAsync(30_001);
      expect(await stalled).toBe(false);
    } finally { vi.useRealTimers(); }
  });

  it("hands the exact prefetched URL to the worker without another transfer", async () => {
    const entries = new Map<string, Response>();
    const cache = { async put(key: string, value: Response) { const bytes = await value.arrayBuffer(); entries.set(key, new Response(bytes, { headers: value.headers })); }, async match(key: string | Request) { return entries.get(typeof key === "string" ? key : key.url)?.clone(); }, async delete(key: string | Request) { return entries.delete(typeof key === "string" ? key : key.url); }, async keys() { return [...entries.keys()].map((key) => new Request(key)); } };
    const savedLocation = globalThis.location, savedCaches = globalThis.caches, origin = "https://norms.semio-tech.com";
    Object.defineProperty(globalThis, "location", { configurable: true, value: { origin } });
    Object.defineProperty(globalThis, "caches", { configurable: true, value: { open: async () => cache } });
    try {
      let transfers = 0;
      const request = (async (url: URL) => {
        if (url.pathname.endsWith(".json")) return Response.json(fixture.download.catalog);
        transfers++;
        return new Response(new Uint8Array(url.pathname.endsWith("a.wasm.gz.bin") ? 3 : 5));
      }) as typeof fetch;
      await downloadNormsCores(origin + "/", ["norm-energy"], new AbortController().signal, () => {}, request, fixture.download.bootVersion);
      const worker = createTransientCoreCacheV1(origin);
      for (const file of fixture.download.catalog.modules[0]!.files) {
        const url = new URL(`🔌️plugin-modules/${file.path}`, origin + "/");
        url.searchParams.set("v", String(fixture.download.bootVersion));
        const response = await worker.read(url.href);
        expect((await response!.arrayBuffer()).byteLength).toBe(file.bytes);
        url.search = "?h=receipt";
        expect(await worker.read(url.href)).toBeUndefined();
      }
      const reused: number[] = [];
      await downloadNormsCores(origin + "/", ["norm-energy"], new AbortController().signal, (state) => reused.push(normsDownloadPercent(state)), request, fixture.download.bootVersion);
      expect(transfers).toBe(2);
      expect(reused).toEqual(fixture.download.percentages);
    } finally { Object.defineProperty(globalThis, "location", { configurable: true, value: savedLocation }); Object.defineProperty(globalThis, "caches", { configurable: true, value: savedCaches }); }
  });

  it("removes completed cached cores when a later download is cancelled", async () => {
    const entries = new Map<string, Response>(), controller = new AbortController();
    const cache = { async put(key: string, value: Response) { const bytes = await value.arrayBuffer(); entries.set(key, new Response(bytes, { headers: value.headers })); }, async match(key: string | Request) { return entries.get(typeof key === "string" ? key : key.url)?.clone(); }, async delete(key: string | Request) { return entries.delete(typeof key === "string" ? key : key.url); }, async keys() { return [...entries.keys()].map((key) => new Request(key)); } };
    const savedLocation = globalThis.location, savedCaches = globalThis.caches;
    Object.defineProperty(globalThis, "location", { configurable: true, value: { origin: "https://norms.semio-tech.com" } });
    Object.defineProperty(globalThis, "caches", { configurable: true, value: { open: async () => cache } });
    try {
      const request = (async (url: URL) => {
        if (url.pathname.endsWith(".json")) return Response.json(fixture.download.catalog);
        if (url.pathname.endsWith("b.wasm.gz.bin")) controller.abort();
        return new Response(new Uint8Array(3));
      }) as typeof fetch;
      await expect(downloadNormsCores("https://norms.semio-tech.com/", ["norm-energy"], controller.signal, () => {}, request, fixture.download.bootVersion)).rejects.toThrow();
      expect(entries.size).toBe(0);
    } finally { Object.defineProperty(globalThis, "location", { configurable: true, value: savedLocation }); Object.defineProperty(globalThis, "caches", { configurable: true, value: savedCaches }); }
  });

  it("keeps download progress monotone if storage fails after consuming a stream", async () => {
    const savedLocation = globalThis.location, savedCaches = globalThis.caches;
    Object.defineProperty(globalThis, "location", { configurable: true, value: { origin: "https://norms.semio-tech.com" } });
    Object.defineProperty(globalThis, "caches", { configurable: true, value: { open: async () => ({ keys: async () => [], put: async (_key: string, response: Response) => { await response.arrayBuffer(); throw new Error("quota"); } }) } });
    try {
      let transfers = 0;
      const request = (async (url: URL) => {
        if (url.pathname.endsWith(".json")) return Response.json(fixture.download.catalog);
        transfers++;
        return new Response(new Uint8Array(url.pathname.endsWith("a.wasm.gz.bin") ? 3 : 5));
      }) as typeof fetch;
      const seen: number[] = [];
      await downloadNormsCores("https://norms.semio-tech.com/", ["norm-energy"], new AbortController().signal, (state) => seen.push(state.loaded), request, fixture.download.bootVersion);
      expect(transfers).toBe(4);
      expect(seen).toEqual([...seen].sort((a, b) => a - b));
      expect(seen.at(-1)).toBe(8);
    } finally { Object.defineProperty(globalThis, "location", { configurable: true, value: savedLocation }); Object.defineProperty(globalThis, "caches", { configurable: true, value: savedCaches }); }
  });

  it("maps catalog plugins to their own deployment regardless of source order", () => {
    expect(normsSiteModules(catalogOrder.components, catalogOrder.sources)).toEqual(catalogOrder.expected);
    expect(() => normsSiteModules(catalogOrder.components, catalogOrder.sources.slice(0, 1))).toThrow("owned deployment source");
    expect(() => normsSiteModules(catalogOrder.components, [...catalogOrder.sources, catalogOrder.sources[0]!])).toThrow("owned deployment source");
  });

  it("admits only matching managed module receipts and rejects changed bytes", async () => {
    const cut = managedBrowser.cut, root = directory({}), modules = join(root, "c", cut, "browser", "release", "modules"), dir = join(modules, "norm"), receiptDir = join(modules, ".r", "norm");
    const owner = managedBrowser.owner, file = join(dir, managedBrowser.file);
    mkdirSync(dir, { recursive: true }); mkdirSync(receiptDir, { recursive: true });
    writeFileSync(file, managedBrowser.before);
    writeFileSync(join(dir, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files: [managedBrowser.file] }));
    const identity = { owner, plugin: managedBrowser.plugin, package: managedBrowser.package, profile: "release" as const, sourceTreeDigest: "b".repeat(64), provenanceSha256: "c".repeat(64), sourceCutDigest: cut };
    writeFileSync(join(receiptDir, "receipt.json"), JSON.stringify(await captureBrowserReceiptV1(new Map([[managedBrowser.file, file]]), identity)));
    const selected = [{ pluginId: managedBrowser.plugin, packageName: managedBrowser.package, directory: "norm", owner }];
    try {
      await expect(verifyNormsModuleRoot(modules, selected)).resolves.toBeUndefined();
      await expect(verifyNormsModuleRoot(modules, [{ ...selected[0]!, pluginId: "other" }])).rejects.toThrow("identity mismatch");
      writeFileSync(file, managedBrowser.after);
      await expect(verifyNormsModuleRoot(modules, selected)).rejects.toThrow("does not match");
    } finally { rmSync(root, { recursive: true, force: true }); }
  });

  it("publishes each catalog ID with its own compressed core", async () => {
    const root = directory({ "bundle/index.html": "<!doctype html><html><head></head><body></body></html>", "bundle/CNAME": `${NORMS_SITE_POLICY.host}\n` });
    const bundle = join(root, "bundle"), output = join(root, "site");
    const sources = catalogOrder.sources.map((row) => {
      const name = row.root.split("/").at(-1)!, module = join(root, name), binding = `${name}.js`, core = `${name}.core.wasm`;
      mkdirSync(module, { recursive: true });
      writeFileSync(join(module, binding), `export function instantiate(getCoreModule, imports, instantiateCore, options) { return getCoreModule('${core}'); }`);
      writeFileSync(join(module, core), name);
      const pluginId = catalogOrder.components.find((component) => component.directory === name)!.pluginId;
      writeFileSync(join(module, "🔣️.json"), JSON.stringify({ manifest: { pluginId } }));
      writeFileSync(join(module, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: row.owner, files: [binding, core, "🔣️.json"] }));
      return { ...row, root: module, destination: `🔌️plugin-modules/${name}` };
    });
    try {
      const written = await assembleNormsSite(bundle, output, sources, normsSiteModules(catalogOrder.components, sources), { leaseDirectory: join(root, "leases") });
      expect(normsSiteFindings(output, { host: "norms.semio-tech.com", fileLimitBytes: 1e9, siteLimitBytes: 1e9, requiredFiles: [] })).toEqual([]);
      for (const component of catalogOrder.components) {
        const published = written.modules.find((row) => row.pluginId === component.pluginId)!;
        expect(published.files.map((file) => file.path)).toEqual([`${component.directory}/${component.directory}.core.wasm.gz.bin`]);
        expect(gunzipSync(readFileSync(join(output, "🔌️plugin-modules", published.files[0]!.path))).toString()).toBe(component.directory);
      }
      const swapped = { ...written, modules: written.modules.map((row, index) => ({ ...row, files: written.modules[1 - index]!.files })) };
      writeFileSync(join(output, "🔌️plugin-modules/🧾️catalog.json"), JSON.stringify(swapped));
      expect(normsSiteFindings(output, { host: "norms.semio-tech.com", fileLimitBytes: 1e9, siteLimitBytes: 1e9, requiredFiles: [] }).filter((finding) => finding.includes("descriptor identity mismatch"))).toHaveLength(2);
    } finally { rmSync(root, { recursive: true, force: true }); }
  });

  it("assembles one directory with compressed cores, their catalog and a 404 page", async () => {
    const core = new Uint8Array(4096).fill(7);
    const html = "<!doctype html><html><head></head><body><p></p></body></html>";
    const bundle = directory({ "index.html": html, CNAME: "norms.semio-tech.com\n", ".nojekyll": "", "LICENSE.txt": "", "licences.txt": "", "preview.jpg": new Uint8Array([0xff, 0xd8, 0xff, 0xd9]) });
    const module = directory({ "n.js": "export function instantiate(getCoreModule, imports, instantiateCore, options) { return getCoreModule('n.core.wasm'); }", "n.core.wasm": core, "🔣️.json": JSON.stringify({ manifest: { pluginId: "norm" } }), ".semio-artifact.json": JSON.stringify({ version: 1, owner: "test", files: ["n.js", "n.core.wasm", "types/n.d.ts", "🔣️.json"] }), "types/n.d.ts": "export {};" });
    const root = directory({}), output = join(root, "site");
    try {
      const written = await assembleNormsSite(bundle, output, [{ root: module, destination: "🔌️plugin-modules/n", owner: "test" }], [{ pluginId: "norm", directory: "🔌️plugin-modules/n" }], { leaseDirectory: join(root, "leases") });
      expect(catalog(written)).toBe(true);
      expect(existsSync(join(output, "🔌️plugin-modules/n/types"))).toBe(false);
      expect(written.modules[0]!.files.map((file) => file.path)).toEqual(["n/n.core.wasm.gz.bin"]);
      const unpacked = gunzipSync(readFileSync(join(output, "🔌️plugin-modules", written.modules[0]!.files[0]!.path)));
      expect(createHash("sha256").update(unpacked).digest("hex")).toBe(createHash("sha256").update(core).digest("hex"));
      expect(readFileSync(join(output, "index.html"), "utf8")).toBe(normsPageHtml(html));
      expect(readFileSync(join(output, "404.html"), "utf8")).toBe(normsPageHtml(html, true));
      expect(normsSiteFindings(output)).toEqual([]);
    } finally { for (const path of [bundle, module, root]) rmSync(path, { recursive: true, force: true }); }
  });

  it("keeps the previous release on candidate failure and refuses a Pages checkout", async () => {
    const html = (text: string) => `<!doctype html><html><head></head><body>${text}</body></html>`;
    const root = directory({ "bundle/index.html": html(publication.candidate), "bundle/CNAME": `${NORMS_SITE_POLICY.host}\n`, "site/index.html": html(publication.previous), "site/CNAME": `${NORMS_SITE_POLICY.host}\n`, "site/.nojekyll": "", "site/🔌️plugin-modules/🧾️catalog.json": '{"version":1,"modules":[]}', "pages/.git": publication.checkout,
      "module/n.js": "export function instantiate(getCoreModule, imports, instantiateCore, options) { return getCoreModule('n.core.wasm'); }", "module/n.core.wasm": "fixture", "module/🔣️.json": '{"manifest":{"pluginId":"norm"}}', "module/.semio-artifact.json": '{"version":1,"owner":"test","files":["n.js","n.core.wasm","🔣️.json"]}' });
    try {
      const options = { leaseDirectory: join(root, "leases") };
      const source = { root: join(root, "module"), destination: "🔌️plugin-modules/n", owner: "test" };
      const assemble = (destination: string, finalize?: (candidate: string) => void) => assembleNormsSite(join(root, "bundle"), join(root, destination), [source], [{ pluginId: "norm", directory: source.destination }], { ...options, finalize });
      await expect(assemble("site", () => { throw new Error(publication.failure); })).rejects.toThrow(publication.failure);
      expect(new JSDOM(readFileSync(join(root, "site/index.html"), "utf8")).window.document.body.textContent).toBe(publication.previous);
      await expect(assemble("pages")).rejects.toThrow("checkout");
      expect(readFileSync(join(root, "pages/.git"), "utf8")).toBe(publication.checkout);
      const previous = join(root, `.nx-${createHash("sha256").update(join(root, "site")).digest("hex").slice(0, 16)}`);
      renameSync(join(root, "site"), previous);
      await expect(assemble("site", () => { throw new Error(publication.failure); })).rejects.toThrow(publication.failure);
      expect(new JSDOM(readFileSync(join(root, "site/index.html"), "utf8")).window.document.body.textContent).toBe(publication.previous);
      await assemble("site");
      expect(new JSDOM(readFileSync(join(root, "site/index.html"), "utf8")).window.document.body.textContent?.trim()).toBe(publication.candidate);
    } finally { rmSync(root, { recursive: true, force: true }); }
  });
});
