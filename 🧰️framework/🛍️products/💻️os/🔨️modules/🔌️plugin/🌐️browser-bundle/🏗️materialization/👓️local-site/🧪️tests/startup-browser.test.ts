import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { join } from "node:path";
import { chromium } from "playwright";
import { copyBrowserArtifacts } from "../../../📦️distribution/🟦️.ts";
import { prepareReleaseV1, releaseSiteV1 } from "../../../../../🧑‍💻dev/🚚️distribution/🏷️release/🟦️.ts";
import { compilePublishedCoreModuleV1 } from "../../../../../🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts";
import { projectLocalSiteStartupV1, verifyLocalSiteStartupV1, verifyPublishedLocalSiteStartupV1 } from "../🚀️startup/🟦️.ts";
import fixture from "./startup-browser.json" with { type: "json" };

const available = existsSync(chromium.executablePath());
const facts = (bytes: Uint8Array) => ({ bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") });

test.skipIf(!available)("a newly activated worker serves the held runtime offline before lazy filling", async () => {
  const generated = join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "sw-start-")), vite = join(root, "vite"), output = join(root, "release");
  const sources = [
    { root: join(root, "component"), owner: "component", destination: "plugins/component", shimDirectory: "plugins/vendor" },
    { root: join(root, "shim"), owner: "browser-support:preview2", destination: "plugins/vendor" },
  ];
  const data = [{ "🌉️bridge.js": Buffer.from(fixture.bridge), "component.js": Buffer.from(fixture.binding), "component.core.wasm": Buffer.from(fixture.core) }, { "io.js": Buffer.from(fixture.shim) }];
  let encoded = false, coreRequests = 0;
  const server = createServer(async (request, response) => {
    try {
      const path = decodeURIComponent(new URL(request.url!, "http://localhost").pathname).replace(/^\//u, "");
      if (path === "harness") return void response.writeHead(200, { "content-type": "text/html" }).end("<!doctype html><title>worker test</title>");
      const bytes = await readFile(join(output, path));
      if (path.endsWith(".wasm.gz.bin")) coreRequests++;
      response.writeHead(200, { "content-type": path.endsWith(".js") ? "text/javascript" : "application/octet-stream", ...(encoded && path.endsWith(".wasm.gz.bin") ? { "content-encoding": "gzip" } : {}) }).end(bytes);
    } catch { response.writeHead(404).end(); }
  });
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    const members = await Promise.all(sources.map(async (source, index) => {
      const files = data[index]!, names = Object.keys(files);
      await mkdir(source.root, { recursive: true });
      for (const [name, bytes] of Object.entries(files)) await writeFile(join(source.root, name), bytes);
      await writeFile(join(source.root, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: source.owner, files: names }));
      return { path: source.root, owner: source.owner, files: names, fileBytes: Object.fromEntries(Object.entries(files).map(([name, bytes]) => [name, bytes.length])), fileDigests: Object.fromEntries(Object.entries(files).map(([name, bytes]) => [name, facts(bytes).sha256])) };
    }));
    await mkdir(join(vite, "assets"), { recursive: true });
    await writeFile(join(vite, "index.html"), '<html><head></head><body><script type="module" src="/assets/entry.js"></script></body></html>');
    await writeFile(join(vite, "assets/entry.js"), "export {};");
    await writeFile(join(vite, "assets/lazy.js"), "export const lazy = 999;");
    await copyBrowserArtifacts(vite, sources, { gzipComponentCores: true });
    const startup = await projectLocalSiteStartupV1(sources, members, (root, name) => readFile(join(root, name)));
    const core = { path: "plugins/component/component.core.wasm.gz.bin", ...facts(Buffer.from(fixture.core)) }, names = [...startup.map(row => row.path), core.path];
    const files = await Promise.all(names.map(async path => ({ path, ...facts(await readFile(join(vite, path))) })));
    verifyLocalSiteStartupV1(startup, { files: names, fileBytes: Object.fromEntries(files.map(row => [row.path, row.bytes])), fileDigests: Object.fromEntries(files.map(row => [row.path, row.sha256])) });
    const prepared = await prepareReleaseV1({ source: vite, output, site: releaseSiteV1("stdio-ifc-4x3"), kind: "release", coreContent: [core], start: [...names, "assets/entry.js"] });
    verifyPublishedLocalSiteStartupV1(startup, [core], prepared.release.files);
    const lazy = prepared.release.files.find(row => row.path === "assets/lazy.js")!;
    expect(lazy.start).toBeUndefined();
    await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
    const origin = `http://127.0.0.1:${(server.address() as { port: number }).port}`;
    browser = await chromium.launch({ headless: true });
    for (const contentEncoding of [false, true]) {
      encoded = contentEncoding;
      const before = coreRequests, context = await browser.newContext(), page = await context.newPage();
      try {
        await page.goto(origin + "/harness");
        await page.evaluate(async () => { await navigator.serviceWorker.register("/semio-offline.js"); await navigator.serviceWorker.ready; if (!navigator.serviceWorker.controller) await new Promise<void>(resolve => navigator.serviceWorker.addEventListener("controllerchange", () => resolve(), { once: true })); });
        expect(await page.evaluate(async sha => !!(await (await caches.open("semio-content-v2")).match(new URL("/__semio/" + sha, location.href))), lazy.sha256)).toBe(false);
        expect(coreRequests - before).toBe(1);
        await context.setOffline(true);
        const result = await page.evaluate(async ({ corePath, compileSource }) => {
          const compile = (0, eval)("(" + compileSource + ")") as (response: Response, url: string, maximum: undefined, grant: (body: ReadableStream<Uint8Array>) => ReadableStream<Uint8Array>) => Promise<WebAssembly.Module>;
          const bridgePath = "/plugins/component/🌉️bridge.js";
          const bridge = await import(/* @vite-ignore */ bridgePath);
          const requested: string[] = [];
          const answer = await bridge.instantiate(async (name: string) => {
            const path = "plugins/component/" + name;
            requested.push(path);
            return compile(await fetch("/" + path), path, undefined, body => body);
          }, {}, undefined, undefined);
          const absent = await fetch("/assets/lazy.js").then(response => !response.ok, () => true);
          return { answer, absent, requested, corePath };
        }, { corePath: core.path, compileSource: compilePublishedCoreModuleV1.toString() });
        expect(result.answer).toBe(fixture.answer);
        expect(result.absent).toBe(true);
        expect(result.requested).toEqual([result.corePath]);
        expect(coreRequests - before).toBe(1);
      } finally { await context.close(); }
    }
  } finally {
    await browser?.close();
    server.closeAllConnections();
    server.close();
    await rm(root, { recursive: true, force: true });
  }
}, 60_000);
