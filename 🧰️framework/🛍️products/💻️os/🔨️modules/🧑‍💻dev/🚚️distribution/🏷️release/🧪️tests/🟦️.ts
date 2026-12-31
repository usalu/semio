/** 🧪️ Stages a release from a fixture distribution and downloads it from a plain and from a `content-encoding` static server; digests are checked against `node:crypto` and gzip against `node:zlib`. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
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
import { gunzipSync, gzipSync } from "node:zlib";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import { PREVIEW_CHROME_STYLE_V1 } from "../../🚀️boot/🩺️support/🟨️.js";
import { promoteSiteV1, SITE_MANIFEST } from "../../../🌐️site/📤️publication/🟦️.ts";
import { notFoundAppPageV1 } from "../../🧭️recovery/🟦️.ts";
import { prepareReleaseV1, releaseReadmeV1, releasePageV1, releaseSiteV1, stageReleaseV1 } from "../🟦️.ts";
import schema from "../../🪪️site/🧬️schema/🔣️.json" with { type: "json" };
import sites from "../../🪪️site/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import startupStyle from "./startup-style.json" with { type: "json" };
import identity from "./release-identity.json" with { type: "json" };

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

for (const variant of ["draw", "stdio-gltf"]) test(`${variant} stages its share card and install icons and recovers missing addresses`, async () => {
  const site = releaseSiteV1(variant), page = releasePageV1(fixture.page, "semio-boot.js", site);
  const read = (html: string) => new JSDOM(html).window.document;
  assert.equal(read(page.html).title, site.name);
  assert.equal(read(page.html).querySelector('meta[property="og:image"]')!.getAttribute("content"), `https://${site.host}/${site.social!.image}`);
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
    if (site.readme) assert.equal(await readFile(join(output, "README.md"), "utf8"), releaseReadmeV1(site));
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
    const prepacked = Buffer.concat([wasm, Buffer.from(fixture.prepackedCore.extraSectionHex, "hex")]);
    const encodedPrepacked = gzipSync(prepacked);
    const prepackedPath = `m/🖍️draw/${fixture.prepackedCore.name}`;
    const distribution = [
      ["index.html", fixture.page], [fixture.entry, "export {};"], ["m/🖍️draw/demo.js", fixture.binding],
      ["m/🖍️draw/demo.core.wasm", wasm], [prepackedPath, encodedPrepacked],
      ["m/🖍️draw/preserved.js", fixture.binding.replace("demo.core.wasm", fixture.prepackedCore.name)],
    ] as const;
    for (const [path, bytes] of distribution) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), bytes);
    }
    const release = await stageReleaseV1({ source, output, site });
    assert.equal(release.kind, "preview");
    const production = join(root, "real");
    assert.equal((await stageReleaseV1({ source, output: production, kind: "release", site })).kind, "release");
    const corePath = `m/🖍️draw/demo.core-${sha256(wasm).slice(0, 16)}.wasm.gz.bin`;
    const core = release.files.find(file => file.path === corePath)!;
    assert.ok(core);
    assert.deepEqual(release.files.find(file => file.path === prepackedPath), {
      path: prepackedPath,
      bytes: encodedPrepacked.length,
      sha256: sha256(encodedPrepacked),
      content: { bytes: prepacked.length, sha256: sha256(prepacked) },
    });
    const bootFile = release.files.find(file => file.path.startsWith("semio-boot-"))!;
    assert.deepEqual(release.files.filter(file => file.start).map(file => file.path).sort(),
      ["404.html", "index.html", fixture.entry, bootFile.path, "🧾️packed.json", "manifest.webmanifest", ...site.icons!.map(icon => `icon-${icon.size}.png`)].sort());
    const profiled = await stageReleaseV1({ source, output: join(root, "profiled"), site, start: ["m/🖍️draw/demo.core.wasm", prepackedPath] });
    assert.equal(profiled.files.find(file => file.path === core.path)?.start, true);
    assert.equal(profiled.files.find(file => file.path === prepackedPath)?.start, true);
    assert.deepEqual(gunzipSync(await readFile(join(output, core.path))), wasm);
    assert.ok((await readFile(join(output, "m/🖍️draw/demo.js"), "utf8")).includes(core.path.split("/").pop()!));
    for (const file of release.files) assert.equal(sha256(await readFile(join(output, file.path))), file.sha256, file.path);
    const worker = await readFile(join(output, "semio-offline.js"), "utf8");
    const prefix = `const RELEASE = ${JSON.stringify(release)};\n`;
    assert.ok(worker.startsWith(prefix));
    const body = worker.slice(prefix.length);
    const version = (kind: string, files: unknown, body: string) => sha256(Buffer.from(JSON.stringify([kind, files, sha256(Buffer.from(body))])));
    assert.equal(release.version, version(release.kind, release.files, body));
    assert.notEqual(release.version, version(release.kind, release.files, body + "\n// changed"));
    assert.deepEqual(identity.workers.map(body => version(identity.kind, identity.files, body)), identity.versions);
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


test("streaming release files reject excess bytes and enforce size and digest pairs", async () => {
  const encoded = Buffer.from("encoded"), decoded = Buffer.from("decoded content");
  const file = { path: "core.gz.bin", bytes: encoded.length, sha256: sha256(encoded), content: { bytes: decoded.length, sha256: sha256(decoded) } };
  const entries = new Map<string, Response>();
  const store = { match: async (key: string) => entries.get(key)?.clone(), put: async (key: string, value: Response) => void entries.set(key, value) };
  const base = "https://example.test/";
  const stream = (chunks: Uint8Array[], stalledCancel = false) => {
    let reads = 0, cancelled = false;
    const body = new ReadableStream<Uint8Array>({
      pull(controller) {
        if (reads < chunks.length) controller.enqueue(chunks[reads++]);
        else controller.close();
      },
    }, { highWaterMark: 0 });
    const getReader = body.getReader.bind(body);
    Object.defineProperty(body, "getReader", { value: () => {
      const reader = getReader();
      const cancel = reader.cancel.bind(reader);
      reader.cancel = reason => {
        cancelled = true;
        return stalledCancel ? new Promise<void>(() => {}) : cancel(reason);
      };
      return reader;
    } });
    return {
      fetchFile: async () => new Response(body),
      state: () => ({ reads, cancelled, unlocked: !body.locked }),
    };
  };
  const oversized = stream([Buffer.alloc(decoded.length + 1), Buffer.from("later")], true);
  await assert.rejects(fillReleaseV1({ files: [file] }, { store, base, fetchFile: oversized.fetchFile }), /release.digest-mismatch/);
  assert.deepEqual(oversized.state(), { reads: 1, cancelled: true, unlocked: true });
  assert.equal(entries.size, 0);
  const wrongPair = stream([encoded]);
  await assert.rejects(fillReleaseV1({ files: [{ ...file, bytes: encoded.length + 1 }] }, { store, base, fetchFile: wrongPair.fetchFile }), /release.digest-mismatch/);
  assert.deepEqual(wrongPair.state(), { reads: 1, cancelled: true, unlocked: true });
  assert.equal(entries.size, 0);
  for (const bytes of [encoded, decoded]) {
    entries.clear();
    const valid = stream([bytes]);
    await fillReleaseV1({ files: [file] }, { store, base, fetchFile: valid.fetchFile });
    assert.deepEqual(new Uint8Array(await [...entries.values()][0]!.arrayBuffer()), new Uint8Array(bytes));
    assert.deepEqual(valid.state(), { reads: 1, cancelled: false, unlocked: true });
  }
});

test("prepared output is unpromotable until custody checks settle", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "release-admission-"));
  try {
    const source = join(root, "distribution"), output = join(root, "candidate");
    await mkdir(dirname(join(source, fixture.entry)), { recursive: true });
    await writeFile(join(source, "index.html"), fixture.page);
    await writeFile(join(source, fixture.entry), "export {};");
    const candidate = await prepareReleaseV1({ source, output, site: releaseSiteV1("draw"), kind: "release" });
    assert.equal(await readFile(join(output, fixture.entry), "utf8"), "export {};");
    const receipt = join(output, SITE_MANIFEST);
    await assert.rejects(readFile(receipt), { code: "ENOENT" });
    await assert.rejects(candidate.publishReceipt(AbortSignal.abort(new Error("source admission expired"))), /source admission expired/u);
    await assert.rejects(readFile(receipt), { code: "ENOENT" });
    await candidate.publishReceipt();
    assert.ok((await readFile(receipt, "utf8")).includes(fixture.entry));
    await assert.rejects(candidate.publishReceipt(), { code: "EEXIST" });
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("refuses a generated compressed core replaced after it was written", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "staged-core-"));
  try {
    const source = join(root, "distribution"), output = join(root, "candidate");
    const wasm = Buffer.from(fixture.moduleHex, "hex");
    const replacement = gzipSync(Buffer.concat([wasm, Buffer.from(fixture.prepackedCore.extraSectionHex, "hex")]));
    const name = "demo.core.wasm";
    const staged = "demo.core-" + sha256(wasm).slice(0, 16) + ".wasm.gz.bin";
    for (const [path, bytes] of [["index.html", fixture.page], [fixture.entry, "export {};"], ["demo.js", fixture.binding], [name, wasm]] as const) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), bytes);
    }
    let changed = false;
    await assert.rejects(stageReleaseV1({
      source, output, site: releaseSiteV1("draw"), kind: "release",
      progress: ({ path }) => {
        if (path === "index.html" && !changed) {
          writeFileSync(join(output, staged), replacement);
          changed = true;
        }
      },
    }), /generated core changed/);
    assert.ok(changed);
    await assert.rejects(readFile(join(output, SITE_MANIFEST)), { code: "ENOENT" });
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("refuses a core that expands beyond its attested decoded size", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "bounded-core-"));
  try {
    const source = join(root, "distribution"), output = join(root, "candidate");
    const wasm = Buffer.from(fixture.moduleHex, "hex"), path = fixture.prepackedCore.name;
    const larger = Buffer.concat([wasm, Buffer.from(fixture.prepackedCore.extraSectionHex, "hex")]);
    for (const [file, bytes] of [["index.html", fixture.page], [fixture.entry, "export {};"], [path, gzipSync(larger)]] as const) {
      await mkdir(dirname(join(source, file)), { recursive: true });
      await writeFile(join(source, file), bytes);
    }
    await assert.rejects(stageReleaseV1({
      source, output, site: releaseSiteV1("draw"), kind: "release",
      coreContent: [{ path, bytes: wasm.length, sha256: sha256(wasm) }],
    }), /Decoded core exceeds its attested size/);
    await assert.rejects(readFile(join(output, SITE_MANIFEST)), { code: "ENOENT" });
    const changed = join(root, "same-size-incorrect");
    await assert.rejects(stageReleaseV1({
      source, output: changed, site: releaseSiteV1("draw"), kind: "release",
      coreContent: [{ path, bytes: larger.length, sha256: sha256(wasm) }],
    }), /Decoded core differs from its attested bytes/);
    await assert.rejects(readFile(join(changed, SITE_MANIFEST)), { code: "ENOENT" });
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("parks verified startup styles while leaving other links in the page", () => {
  const page = releasePageV1(startupStyle.html, "semio-boot.js", releaseSiteV1("draw"), new Set(startupStyle.startup));
  assert.equal(page.entry, startupStyle.entry);
  const { window } = new JSDOM(page.html);
  try {
    const { document } = window;
    const verified = document.querySelector("link[data-semio-startup-style]");
    assert.equal(verified?.getAttribute("data-semio-startup-style"), "/assets/editor.css");
    assert.equal(verified?.getAttribute("href"), null);
    assert.equal(verified?.getAttribute("media"), "screen");
    assert.equal(document.querySelector('link[href="assets/auxiliary.css"]')?.getAttribute("rel"), "stylesheet");
  } finally { window.close(); }
});
