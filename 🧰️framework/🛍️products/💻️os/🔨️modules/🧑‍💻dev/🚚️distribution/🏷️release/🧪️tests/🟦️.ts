/** 🧪️ Stages a release from a fixture distribution and downloads it from a plain and from a `content-encoding` static server; digests are checked against `node:crypto` and gzip against `node:zlib`. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import Ajv from "ajv";
import packedSchema from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧬️schema/🔣️.json" with { type: "json" };
import { Ajv2020 } from "ajv/dist/2020.js";
import { JSDOM } from "jsdom";
import { Script, SourceTextModule } from "node:vm";
import { gunzipSync } from "node:zlib";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import { PREVIEW_CHROME_STYLE_V1 } from "../../🚀️boot/🩺️support/🟨️.js";
import { promoteSiteV1, SITE_MANIFEST } from "../../../🌐️site/📤️publication/🟦️.ts";
import { notFoundAppPageV1 } from "../../🧭️recovery/🟦️.ts";
import { releaseReadmeV1, releasePageV1, releaseSiteV1, stageReleaseV1 } from "../🟦️.ts";
import schema from "../../🪪️site/🧬️schema/🔣️.json" with { type: "json" };
import sites from "../../🪪️site/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

test("the preview notice clears the mobile panel while it is open", () => {
  const { panel, preview, visible, whilePanelOpen } = fixture.mobilePreview;
  const { window } = new JSDOM("<body>" + preview + "</body>");
  try {
    const style = window.document.createElement("style");
    style.textContent = PREVIEW_CHROME_STYLE_V1;
    window.document.head.append(style);
    const note = window.document.querySelector("[data-semio-preview]")!;
    const visibility = () => window.getComputedStyle(note).visibility;
    assert.equal(visibility(), visible);
    window.document.body.insertAdjacentHTML("afterbegin", panel);
    assert.equal(visibility(), whilePanelOpen);
    window.document.querySelector("[data-panel]")!.remove();
    assert.equal(visibility(), visible);
  } finally {
    window.close();
  }
});

test("the page boots through the boot module with no fixed language", () => {
  const source = fixture.page.replace("</head>", '<link rel="icon" href="./favicon.svg"></head>');
  const page = releasePageV1(source, "semio-boot.js", releaseSiteV1("draw"));
  assert.equal(page.entry, fixture.entry);
  assert.ok(page.html.includes('src="/semio-boot.js"') && page.html.includes("<html>") && page.html.includes("semio · draw"));
  assert.ok(page.html.includes('href="/favicon.svg"'));
  assert.ok(!page.html.includes("modulepreload") && !page.html.includes("bootstrap"));
});

test("every declared site satisfies the schema and names no default language", () => {
  const validate = new Ajv2020({ strict: true, allErrors: true }).compile(schema);
  assert.ok(validate(sites), JSON.stringify(validate.errors));
  assert.throws(() => releaseSiteV1("unknown"), /unknown/);
});

test("a site brings its title, pictures and install manifest, and a missing address recovers into the application", async () => {
  const site = releaseSiteV1("stdio-gltf"), page = releasePageV1(fixture.page, "semio-boot.js", site);
  const read = (html: string) => new JSDOM(html).window.document;
  assert.equal(read(page.html).title, site.name);
  assert.equal(read(page.html).querySelector('meta[property="og:image"]')!.getAttribute("content"), `https://${site.host}/${site.social!.image}`);
  assert.equal(read(releasePageV1(fixture.page, "semio-boot.js", releaseSiteV1("draw")).html).querySelector('meta[property="og:image"]'), null);
  assert.equal(read(page.html).querySelector('meta[name="description"]')!.getAttribute("content"), `${site.text.en.summary} / ${site.text.de.summary}`);
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "release-site-"));
  try {
    const source = join(root, "distribution"), output = join(root, "release");
    await mkdir(join(source, "b"), { recursive: true });
    for (const [path, bytes] of [["index.html", fixture.page], ["404.html", "other"], [fixture.entry, "export {};"], ...fixture.development.map(path => [path, "development"])] as const) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), bytes);
    }
    const release = await stageReleaseV1({ source, output, site });
    const index = await readFile(join(output, "index.html"), "utf8"), recovery = read(await readFile(join(output, "404.html"), "utf8"));
    assert.equal(recovery.querySelector("base")?.getAttribute("href"), "/");
    assert.equal(recovery.querySelector('meta[name="robots"]')?.getAttribute("content"), "noindex");
    assert.equal(recovery.querySelector('script[type="module"]')?.getAttribute("src"), read(index).querySelector('script[type="module"]')?.getAttribute("src"));
    assert.equal(read(index).querySelector('link[rel="manifest"]')?.getAttribute("href"), "/manifest.webmanifest");
    const manifest = JSON.parse(await readFile(join(output, "manifest.webmanifest"), "utf8"));
    assert.deepEqual(manifest.icons.map((icon: { src: string }) => icon.src), site.icons!.map(icon => `icon-${icon.size}.png`));
    const images = [[site.social!.image, site.social!.source, site.social!.width, site.social!.height] as const, ...site.icons!.map(icon => [`icon-${icon.size}.png`, icon.source, icon.size, icon.size] as const)];
    for (const [name, from, width, height] of images) {
      const bytes = await readFile(join(output, name));
      assert.deepEqual(bytes, await readFile(from));
      assert.deepEqual([bytes.readUInt32BE(16), bytes.readUInt32BE(20)], [width, height]);
      assert.ok(release.files.some(file => file.path === name), name);
    }
    for (const path of fixture.development) assert.ok(!(await readFile(join(output, path)).then(() => true, () => false)), path);
    assert.ok(release.files.some(file => file.path === "404.html"));
    const checkout = join(root, "checkout");
    await mkdir(checkout);
    await writeFile(join(checkout, "CNAME"), site.host + "\n");
    await promoteSiteV1({ candidate: output, receiptSha256: sha256(await readFile(join(output, SITE_MANIFEST))), destination: checkout });
    assert.equal(await readFile(join(checkout, "social.png")).then(sha256), sha256(await readFile(site.social!.source)));
    assert.equal(await readFile(join(checkout, "CNAME"), "utf8"), site.host + "\n");
    assert.equal(await readFile(join(output, "README.md"), "utf8"), releaseReadmeV1(site));
    assert.ok(!release.files.some(file => file.path === "README.md"));
    const boot = await readFile(join(output, (await readdir(output)).find(name => name.startsWith("semio-boot-"))!), "utf8");
    assert.ok(boot.startsWith("const SITE = ") && boot.includes(site.text.de.starting));
    assert.ok(boot.includes(PREVIEW_CHROME_STYLE_V1));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("the packed declaration is present at offline start and preserves an existing manifest", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "release-packed-"));
  try {
    const source = join(root, "distribution");
    await mkdir(join(source, "b"), { recursive: true });
    await writeFile(join(source, "index.html"), fixture.page);
    await writeFile(join(source, fixture.entry), "export {};");
    const validate = new Ajv().compile(packedSchema);
    const filename = "🧾️packed.json";
    const first = join(root, "empty");
    const release = await stageReleaseV1({ source, output: first, site: releaseSiteV1("draw") });
    const text = await readFile(join(first, filename), "utf8");
    assert.ok(validate(JSON.parse(text)), JSON.stringify(validate.errors));
    assert.deepEqual(JSON.parse(text).files, []);
    assert.equal(release.files.find(row => row.path === filename)?.start, true);
    assert.ok((await readFile(join(first, "semio-offline.js"), "utf8")).includes(filename));
    const existing = JSON.stringify({ schema: "semio.web.packed-files/v1", files: [{ path: "m/core.wasm", bytes: 1, sha256: "a".repeat(64), encoding: "gzip", encodedBytes: 1, parts: [{ path: "m/core.wasm.gz.000", bytes: 1, sha256: "b".repeat(64) }] }] });
    assert.ok(validate(JSON.parse(existing)), JSON.stringify(validate.errors));
    await writeFile(join(source, filename), existing);
    const second = join(root, "existing");
    const preserved = await stageReleaseV1({ source, output: second, site: releaseSiteV1("draw") });
    assert.equal(await readFile(join(second, filename), "utf8"), existing);
    assert.equal(preserved.files.find(row => row.path === filename)?.start, true);
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("stages hashed gzip cores and fills a store from both kinds of server, resumably and cancellably", async () => {
  const site = releaseSiteV1("draw");
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "release-"));
  try {
    const source = join(root, "distribution"), output = join(root, "release"), wasm = Buffer.from(fixture.moduleHex, "hex");
    for (const [path, bytes] of [["index.html", fixture.page], [fixture.entry, "export {};"], ["m/🖍️draw/demo.js", fixture.binding], ["m/🖍️draw/demo.core.wasm", wasm]] as const) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), bytes);
    }
    const release = await stageReleaseV1({ source, output, site });
    assert.equal(release.kind, "preview");
    const production = join(root, "real");
    assert.equal((await stageReleaseV1({ source, output: production, kind: "release", site })).kind, "release");
    const core = release.files.find(file => file.path.endsWith(".wasm.gz.bin"))!;
    assert.equal(core.path, `m/🖍️draw/demo.core-${sha256(wasm).slice(0, 16)}.wasm.gz.bin`);
    const bootFile = release.files.find(file => file.path.startsWith("semio-boot-"))!;
    assert.deepEqual(release.files.filter(file => file.start).map(file => file.path).sort(),
      ["404.html", "index.html", fixture.entry, bootFile.path, "🧾️packed.json"].sort());
    const profiled = await stageReleaseV1({ source, output: join(root, "profiled"), site, start: ["m/🖍️draw/demo.core.wasm"] });
    assert.equal(profiled.files.find(file => file.path === core.path)?.start, true);
    assert.deepEqual(gunzipSync(await readFile(join(output, core.path))), wasm);
    assert.ok((await readFile(join(output, "m/🖍️draw/demo.js"), "utf8")).includes(core.path.split("/").pop()!));
    for (const file of release.files) assert.equal(sha256(await readFile(join(output, file.path))), file.sha256, file.path);
    const worker = await readFile(join(output, "semio-offline.js"), "utf8");
    new Script(worker);
    const destination = join(root, "pages");
    const receiptSha256 = sha256(await readFile(join(output, SITE_MANIFEST)));
    await mkdir(destination, { recursive: true });
    await writeFile(join(destination, "CNAME"), site.host + "\n");
    const preview = await promoteSiteV1({ candidate: output, receiptSha256, destination, dryRun: true });
    assert.ok(preview.written.includes("semio-offline.js") && preview.written.includes("semio-release.json"));
    assert.deepEqual(await readdir(destination), ["CNAME"]);
    await promoteSiteV1({ candidate: output, receiptSha256, destination });
    assert.equal(await readFile(join(destination, "semio-offline.js"), "utf8"), worker);
    assert.equal(await readFile(join(destination, "404.html"), "utf8"), notFoundAppPageV1(await readFile(join(destination, "index.html"), "utf8")));
    assert.equal(await readFile(join(destination, "CNAME"), "utf8"), site.host + "\n");
    assert.equal(await readFile(join(destination, ".nojekyll"), "utf8"), "");
    const productionPin = sha256(await readFile(join(production, SITE_MANIFEST)));
    const update = await promoteSiteV1({ candidate: production, receiptSha256: productionPin, destination });
    assert.ok(update.written.includes("semio-offline.js") && update.written.includes("semio-release.json"));
    assert.equal(JSON.parse(await readFile(join(destination, "semio-release.json"), "utf8")).kind, "release");
    assert.equal(await readFile(join(destination, "semio-offline.js"), "utf8"), await readFile(join(production, "semio-offline.js"), "utf8"));
    const boot = (await readdir(output)).find(name => name.startsWith("semio-boot-"))!;
    if (SourceTextModule) new SourceTextModule(await readFile(join(output, boot), "utf8"));
    await assert.rejects(stageReleaseV1({ source, output, site }), /empty/);
    await assert.rejects(stageReleaseV1({ source, output: join(root, "small"), limit: 16, site }), /limit/);
    for (const encoded of [false, true]) {
      let corrupt = false;
      const server = createServer(async (request, response) => {
        const path = decodeURIComponent(request.url!.slice(1));
        const bytes = await readFile(join(output, path));
        response.writeHead(200, encoded && path.endsWith(".gz.bin") ? { "content-encoding": "gzip" } : {});
        response.end(corrupt ? Buffer.from("wrong") : bytes);
      }).listen(0, "127.0.0.1");
      await once(server, "listening");
      const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
      const entries = new Map<string, Response>();
      const store = { match: async (key: string) => entries.get(key)?.clone(), put: async (key: string, value: Response) => void entries.set(key, value) };
      try {
        const seen: number[] = [];
        corrupt = true;
        await assert.rejects(fillReleaseV1(release, { store, base }), /digest-mismatch/);
        assert.equal(entries.size, 0);
        corrupt = false;
        const cancelled = new AbortController();
        cancelled.abort();
        await assert.rejects(fillReleaseV1(release, { store, base, signal: cancelled.signal }), { name: "AbortError" });
        const { total } = await fillReleaseV1(release, { store, base, progress: (step: { done: number }) => seen.push(step.done) });
        assert.equal(seen.at(-1), total);
        assert.equal(entries.size, new Set(release.files.map(file => file.sha256)).size);
        await fillReleaseV1(release, { store, base, fetchFile: () => Promise.reject(new Error("must not fetch")) });
      } finally {
        server.closeAllConnections();
        server.close();
      }
    }
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
