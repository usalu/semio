/** 🧪️ Stages a release from a fixture distribution and downloads it from a plain and from a `content-encoding` static server; digests are checked against `node:crypto` and gzip against `node:zlib`. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";
import { JSDOM } from "jsdom";
import { Script, SourceTextModule } from "node:vm";
import { gunzipSync } from "node:zlib";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import { releaseNotFoundPageV1, releaseReadmeV1, releasePageV1, releaseSiteV1, stageReleaseV1 } from "../🟦️.ts";
import schema from "../../🪪️site/🧬️schema/🔣️.json" with { type: "json" };
import sites from "../../🪪️site/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

test("the page boots through the boot module with no fixed language", () => {
  const page = releasePageV1(fixture.page, "semio-boot.js", releaseSiteV1("draw"));
  assert.equal(page.entry, fixture.entry);
  assert.ok(page.html.includes('src="/semio-boot.js"') && page.html.includes("<html>") && page.html.includes("semio · draw"));
  assert.ok(!page.html.includes("modulepreload") && !page.html.includes("bootstrap"));
});

test("every declared site satisfies the schema and names no default language", () => {
  const validate = new Ajv2020({ strict: true, allErrors: true }).compile(schema);
  assert.ok(validate(sites), JSON.stringify(validate.errors));
  assert.throws(() => releaseSiteV1("unknown"), /unknown/);
});

test("a site gives the page its own title and description and may bring its own page for a missing address", async () => {
  const site = releaseSiteV1("stdio-gltf"), page = releasePageV1(fixture.page, "semio-boot.js", site);
  const read = (html: string) => new JSDOM(html).window.document;
  assert.equal(read(page.html).title, site.name);
  assert.equal(read(page.html).querySelector('meta[property="og:image"]')!.getAttribute("content"), `https://${site.host}/${site.social!.image}`);
  assert.equal(read(releasePageV1(fixture.page, "semio-boot.js", releaseSiteV1("draw")).html).querySelector('meta[property="og:image"]'), null);
  assert.equal(read(page.html).querySelector('meta[name="description"]')!.getAttribute("content"), `${site.text.en.summary} / ${site.text.de.summary}`);
  const missing = read(releaseNotFoundPageV1(site));
  assert.deepEqual([...missing.querySelectorAll("section[lang]")].map(one => [one.getAttribute("lang"), one.querySelector("h1")!.textContent]), [["en", site.notFound!.en.title], ["de", site.notFound!.de.title]]);
  assert.equal(missing.querySelectorAll('a[href="/"]').length, 2);
  assert.equal(missing.querySelector("script"), null);
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "release-site-"));
  try {
    const source = join(root, "distribution"), output = join(root, "release");
    await mkdir(join(source, "b"), { recursive: true });
    for (const [path, bytes] of [["index.html", fixture.page], ["404.html", fixture.page], [fixture.entry, "export {};"]] as const) await writeFile(join(source, path), bytes);
    const release = await stageReleaseV1({ source, output, site });
    assert.equal(await readFile(join(output, "404.html"), "utf8"), releaseNotFoundPageV1(site));
    assert.ok(release.files.some(file => file.path === "404.html"));
    assert.equal(await readFile(join(output, "README.md"), "utf8"), releaseReadmeV1(site));
    assert.ok(!release.files.some(file => file.path === "README.md"));
    const boot = await readFile(join(output, (await readdir(output)).find(name => name.startsWith("semio-boot-"))!), "utf8");
    assert.ok(boot.startsWith("const SITE = ") && boot.includes(site.text.de.starting));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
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
    assert.equal((await stageReleaseV1({ source, output: join(root, "real"), kind: "release", site })).kind, "release");
    const core = release.files.find(file => file.path.endsWith(".wasm.gz.bin"))!;
    assert.equal(core.path, `m/🖍️draw/demo.core-${sha256(wasm).slice(0, 16)}.wasm.gz.bin`);
    assert.deepEqual(gunzipSync(await readFile(join(output, core.path))), wasm);
    assert.ok((await readFile(join(output, "m/🖍️draw/demo.js"), "utf8")).includes(core.path.split("/").pop()!));
    for (const file of release.files) assert.equal(sha256(await readFile(join(output, file.path))), file.sha256, file.path);
    const worker = await readFile(join(output, "semio-offline.js"), "utf8");
    new Script(worker);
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
