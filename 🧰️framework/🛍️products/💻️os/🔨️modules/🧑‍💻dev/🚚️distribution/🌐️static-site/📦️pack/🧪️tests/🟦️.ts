import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { JSDOM } from "jsdom";
import { packStaticSite } from "../🟦️.ts";
import { publishStaticSite } from "../../🟦️.ts";
import { installStaticRoutesV1 } from "../../🛰️routes/🟦️.ts";
import { withStaticSitePublicationLockV1 } from "../../📤️installation/🟦️.ts";
import publication from "../../🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

const put = async (root: string, leaf: string, bytes: string | Uint8Array) => {
  const file = join(root, leaf);
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, bytes);
};

for (const row of fixture.entryCases) test(`the packer handles ${row.name}`, async () => {
  const work = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "packed-entry-"));
  const source = join(work, "source"), out = join(work, "out");
  try {
    const markup = `<html><body><script type="module" src="${row.src}"></script></body></html>`;
    await put(source, "index.html", "<html><body></body></html>");
    await put(source, row.page, markup);
    if (row.asset !== null) await put(source, row.asset, "export {};");
    const pack = packStaticSite({ source, out });
    if (row.expected === null) {
      await expect(pack).rejects.toThrow("Missing local module entry");
      await expect(readFile(join(out, "semio-site.json"))).rejects.toHaveProperty("code", "ENOENT");
      return;
    }
    const origin = "https://fixture.invalid";
    const { window } = new JSDOM(markup, { url: `${origin}/${row.page}` });
    const destination = window.document.querySelector("script")!.src;
    window.close();
    expect(destination).toBe(origin + row.expected);
    expect((await pack).entries).toEqual([row.expected]);
  } finally { await rm(work, { recursive: true, force: true }); }
});

test("publication refuses an omitted module from a valid versioned pack", async () => {
  const work = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "packed-omitted-entry-"));
  const source = join(work, "source"), out = join(work, "out"), target = join(work, "checkout");
  const versioned = { stableRoots: [] }, site = { ...publication.site, versioned, omit: ["assets/"] };
  try {
    await put(source, "index.html", '<html><head></head><body><script type="module" src="/assets/app.js"></script></body></html>');
    await put(source, "assets/app.js", "export {};");
    await put(target, ".git/HEAD", "fixture");
    await put(target, "CNAME", site.host);
    await packStaticSite({ source, out, versioned });
    await expect(publishStaticSite({ source: out, target, site, image: new Uint8Array() })).rejects.toThrow("module entry omitted");
    await expect(readFile(join(target, "index.html"))).rejects.toHaveProperty("code", "ENOENT");
  } finally { await rm(work, { recursive: true, force: true }); }
});

test("a managed CAD gzip core is split, served unchanged, and checked inside its gzip layer", async () => {
  const work = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "packed-cad-"));
  try {
    const source = join(work, "source"), target = join(work, "checkout");
    const pack = (out: string) => packStaticSite({ source, out, splitAboveBytes: fixture.splitAboveBytes, partBytes: fixture.partBytes, documentStorage: "application" });
    const site = publication.site;
    await put(source, "index.html", `<html><head></head><body><script type="module" src="${fixture.entry}"></script></body></html>`);
    await put(source, fixture.entry.slice(1), "export {};");
    await put(target, ".git/HEAD", "fixture");
    await put(target, "CNAME", site.host);
    const encode = async (plain: Uint8Array) => new Uint8Array(await new Response(new Blob([new Uint8Array(plain)]).stream().pipeThrough(new CompressionStream("gzip"))).arrayBuffer());
    const original = Buffer.from(fixture.program, "hex"), compressed = await encode(original);
    await put(source, fixture.core, compressed);
    const out = join(work, "site"), manifest = await pack(out), file = manifest.files[0]!;
    expect(manifest.entries).toEqual([fixture.entry]);
    expect(manifest.files).toHaveLength(1);
    expect(file.path).toBe("/" + fixture.core);
    expect(file.type).toBe("application/octet-stream");
    expect(file.encoding).toBe("identity");
    expect(file.bytes).toBe(compressed.length);
    expect(file.sha256).toBe(createHash("sha256").update(compressed).digest("hex"));
    expect(file.parts.length).toBeGreaterThan(1);
    expect(file.parts.every(part => part.bytes <= fixture.partBytes)).toBe(true);
    const origin = "https://fixture.invalid";
    let damaged = false;
    const scope = {
      location: new URL(origin),
      get caches() { throw new DOMException("Cache storage denied", "SecurityError"); },
      fetch: async (path: string) => {
        const url = new URL(path, origin);
        if ([fixture.documentRequest, fixture.blobRequest].includes(url.pathname + url.search)) return new Response(fixture.applicationStorage);
        const bytes = await readFile(join(out, url.pathname.slice(1)));
        if (damaged) bytes[0] = bytes[0]! ^ 1;
        return new Response(bytes);
      },
    } as unknown as typeof globalThis;
    installStaticRoutesV1(manifest, scope);
    for (const request of [fixture.documentRequest, fixture.blobRequest]) expect(await (await scope.fetch(origin + request)).text()).toBe(fixture.applicationStorage);
    const payload = await scope.fetch(origin + file.path);
    expect(payload.headers.get("content-type")).toBe(file.type);
    const served = new Uint8Array(await payload.arrayBuffer());
    expect(served).toEqual(compressed);
    const decoded = new Response(served).body!.pipeThrough(new DecompressionStream("gzip"));
    expect(new Uint8Array(await new Response(decoded).arrayBuffer())).toEqual(new Uint8Array(original));
    damaged = true;
    await expect((await scope.fetch(origin + file.path)).arrayBuffer()).rejects.toThrow("part checksum");
    const publish = () => publishStaticSite({ source: out, target, site, image: new Uint8Array() });
    await withStaticSitePublicationLockV1(target, async () => {
      await expect(publish()).rejects.toThrow("Publication already running");
      await expect(readFile(join(target, "index.html"))).rejects.toHaveProperty("code", "ENOENT");
    });
    await publish();
    await put(source, fixture.core, await encode(new TextEncoder().encode(fixture.refused)));
    const refused = join(work, "refused");
    await pack(refused);
    await expect(publishStaticSite({ source: refused, target, site, image: new Uint8Array() })).rejects.toThrow("absolute-path");
  } finally { await rm(work, { recursive: true, force: true }); }
});

test("a versioned pack preserves document URLs and scopes its executable assets and parts", async () => {
  const work = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "packed-versioned-"));
  try {
    const source = join(work, "source"), out = join(work, "site");
    const asset = "/cad-assets/starter.json";
    await put(source, "index.html", `<html><head><link rel="stylesheet" href="./assets/app.css"></head><body><script type="module" src="${fixture.entry}"></script></body></html>`);
    await put(source, "assets/app.css", ":root{background: url(/assets/cursor.svg)}");
    await put(source, "assets/cursor.svg", "<svg/>");
    await put(source, fixture.entry.slice(1), `export const data = "${asset}", core="/${fixture.core}", preload=["assets/app.css"];`);
    await put(source, asset.slice(1), "{}");
    await put(source, fixture.core, new Uint8Array(await new Response(new Blob([Buffer.from(fixture.program, "hex")]).stream().pipeThrough(new CompressionStream("gzip"))).arrayBuffer()));
    const manifest = await packStaticSite({ source, out, versioned: { stableRoots: ["cad-assets"] }, splitAboveBytes: fixture.splitAboveBytes, partBytes: fixture.partBytes });
    expect(manifest.release).toMatch(/^[a-f0-9]{12}$/u);
    const scope = `/r/${manifest.release}`;
    expect(manifest.entries).toEqual([`${scope}${fixture.entry}`]);
    expect(manifest.files[0]?.path).toBe(`${scope}/${fixture.core}`);
    expect(manifest.files[0]?.parts.every(part => part.path.startsWith(`${scope}/semio-parts/`))).toBe(true);
    const index = await readFile(join(out, "index.html"), "utf8");
    expect(index).toContain(`href="${scope}/assets/app.css"`);
    expect(index).toContain(`src="${scope}/semio-boot.js"`);
    expect(await readFile(join(out, scope, fixture.entry), "utf8")).toContain(`data = "${asset}"`);
    expect(await readFile(join(out, scope, fixture.entry), "utf8")).toContain(`preload=["${scope.slice(1)}/assets/app.css"]`);
    expect(await readFile(join(out, asset), "utf8")).toBe("{}");
    expect(await readFile(join(out, scope, fixture.entry), "utf8")).toContain("core=\"" + scope + "/" + fixture.core + "\"");
  } finally { await rm(work, { recursive: true, force: true }); }
});

test("publishing new releases keeps the previous assets live through installation", async () => {
  const work = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "packed-retained-"));
  try {
    const source = join(work, "source"), target = join(work, "site");
    const site = { ...publication.site, versioned: { stableRoots: ["cad-assets"] } };
    const asset = "cad-assets/starter.json";
    await put(source, "index.html", `<html><head></head><body><script type="module" src="${fixture.entry}"></script></body></html>`);
    await put(source, asset, "{}");
    await put(target, ".git/HEAD", "fixture");
    await put(target, "CNAME", site.host);
    async function pack(value: string) {
      await put(source, fixture.entry.slice(1), `export default "${value}";`);
      const out = join(work, value);
      const manifest = await packStaticSite({ source, out, versioned: site.versioned });
      return { out, release: manifest.release!, entry: manifest.entries[0]! };
    }
    const first = await pack("first");
    await publishStaticSite({ source: first.out, target, site, image: new Uint8Array() });
    const entry = join(target, first.entry), bytes = await readFile(entry, "utf8");
    const second = await pack("second");
    let checked = false;
    await publishStaticSite({ source: second.out, target, site, image: new Uint8Array(), progress: row => {
      if (row.phase !== "apply" || row.path === "index.html" || checked) return;
      checked = true;
      expect(Bun.file(entry).size).toBe(Buffer.byteLength(bytes));
    } });
    expect(checked).toBe(true);
    expect(await readFile(entry, "utf8")).toBe(bytes);
    const third = await pack("third");
    const receipt = await publishStaticSite({ source: third.out, target, site, image: new Uint8Array() });
    expect(receipt.release).toBe(third.release);
    expect(await Bun.file(entry).exists()).toBe(false);
    expect(await Bun.file(join(target, second.entry)).exists()).toBe(true);
    expect(await Bun.file(join(target, third.entry)).exists()).toBe(true);
    expect(await readFile(join(target, asset), "utf8")).toBe("{}");
    await put(source, asset, "[]");
    const changed = await pack("changed");
    await expect(publishStaticSite({ source: changed.out, target, site, image: new Uint8Array() })).rejects.toThrow("stable URL changed");
    expect(await readFile(join(target, asset), "utf8")).toBe("{}");
  } finally { await rm(work, { recursive: true, force: true }); }
});

test("a nested release root versions CAD definitions while retaining stable roots and the deployed closure", async () => {
  const work = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "packed-nested-release-root-"));
  try {
    const source = join(work, "source"), target = join(work, "site");
    const nested = "cad-assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/↔️offsetCurve.json";
    const stable = "cad-assets/🌲️concrete-forest-reference/🖼️.png";
    const versioned = { stableRoots: ["cad-assets"], releaseRoots: ["cad-assets/🏗️modelDefinitions"] };
    const site = { ...publication.site, versioned, requiredFiles: [nested] };
    await put(source, "index.html", `<html><head></head><body><script type="module" src="${fixture.entry}"></script></body></html>`);
    await put(source, stable, "stable image");
    await put(source, nested, "first definitions");
    await put(source, fixture.entry.slice(1), `export default ["/${nested}", "/${stable}"];`);
    await put(target, ".git/HEAD", "fixture");
    await put(target, "CNAME", site.host);
    const firstOut = join(work, "first");
    const first = await packStaticSite({ source, out: firstOut, versioned });
    await publishStaticSite({ source: firstOut, target, site, image: new Uint8Array() });
    const firstNested = `r/${first.release}/${nested}`;
    expect(await readFile(join(target, firstNested), "utf8")).toBe("first definitions");
    expect(await readFile(join(target, stable), "utf8")).toBe("stable image");

    await put(source, nested, "second definitions");
    const secondOut = join(work, "second");
    const second = await packStaticSite({ source, out: secondOut, versioned });
    const secondEntry = second.entries[0]!;
    expect(secondEntry.startsWith(`/r/${second.release}/`)).toBe(true);
    const bundled = await readFile(join(secondOut, secondEntry.slice(1)), "utf8");
    expect(bundled).toContain(`/r/${second.release}/${nested}`);
    expect(bundled).toContain(`/${stable}`);
    const receipt = await publishStaticSite({ source: secondOut, target, site, image: new Uint8Array(), deployedRelease: first.release });
    const secondNested = `r/${second.release}/${nested}`;
    expect(await readFile(join(target, firstNested), "utf8")).toBe("first definitions");
    expect(await readFile(join(target, secondNested), "utf8")).toBe("second definitions");
    expect(await readFile(join(target, stable), "utf8")).toBe("stable image");
    expect(receipt.deployedRelease).toBe(first.release);
    expect(receipt.files.some(file => file.path === firstNested)).toBe(true);
    expect(receipt.files.some(file => file.path === secondNested)).toBe(true);
  } finally { await rm(work, { recursive: true, force: true }); }
});

test("nested release roots also route split logical files without a physical subtree", async () => {
  const work = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "packed-logical-release-root-"));
  try {
    const source = join(work, "source"), out = join(work, "site");
    const stable = "cad-assets/🌲️concrete-forest-reference/🖼️.png";
    const core = "cad-assets/🏗️modelDefinitions/📐️spatial.shape/" + fixture.core.split("/").at(-1)!;
    const versioned = { stableRoots: ["cad-assets"], releaseRoots: ["cad-assets/🏗️modelDefinitions"] };
    const raw = Buffer.from(fixture.program, "hex");
    const compressed = new Uint8Array(await new Response(new Blob([raw]).stream().pipeThrough(new CompressionStream("gzip"))).arrayBuffer());
    await put(source, "index.html", "<html><head></head><body><script type=\"module\" src=\"" + fixture.entry + "\"></script></body></html>");
    await put(source, stable, "stable image");
    await put(source, core, compressed);
    await put(source, fixture.entry.slice(1), "export default [\"/" + core + "\", \"/" + stable + "\"];");
    const manifest = await packStaticSite({ source, out, versioned, splitAboveBytes: 1, partBytes: fixture.partBytes });
    const scope = "/r/" + manifest.release;
    expect(manifest.files[0]?.path).toBe(scope + "/" + core.split("/").map(encodeURIComponent).join("/"));
    expect(manifest.files[0]?.parts.every(part => part.path.startsWith(scope + "/semio-parts/"))).toBe(true);
    expect(await Bun.file(join(out, scope.slice(1) + "/" + core)).exists()).toBe(false);
    expect(await Bun.file(join(out, scope.slice(1) + "/cad-assets/🏗️modelDefinitions")).exists()).toBe(false);
    const partPath = manifest.files[0]!.parts[0]!.path.slice(1);
    expect(await Bun.file(join(out, partPath)).exists()).toBe(true);
    const bundled = await readFile(join(out, manifest.entries[0]!.slice(1)), "utf8");
    expect(bundled).toContain("\"/" + scope.slice(1) + "/" + core + "\"");
    expect(bundled).toContain("\"/" + stable + "\"");
    expect(await readFile(join(out, stable), "utf8")).toBe("stable image");
  } finally { await rm(work, { recursive: true, force: true }); }
});
