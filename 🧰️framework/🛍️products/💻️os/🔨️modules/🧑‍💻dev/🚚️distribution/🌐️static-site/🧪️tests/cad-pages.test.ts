import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { publishStaticSite, staticSiteOmits, type StaticSite } from "../🟦️.ts";
import { resolveStaticSiteDirectories } from "../🏃️execution/🟦️.ts";
import { verifyStaticSiteInputs } from "../🎛️sites/🟦️.ts";
import { packStaticSite } from "../📦️pack/🟦️.ts";
import sites from "../🎛️sites/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/cad-pages.json" with { type: "json" };

const cad = sites.cad as StaticSite;
const extensionEntries = fixture.extensions.flatMap(([directory, entry], index) => [
  "🧩️extension-modules/" + directory + "/🔣️.json",
  "🧩️extension-modules/" + directory + "/🌉️bridge.js",
  "🧩️extension-modules/" + directory + "/" + entry,
  fixture.extensionCorePairs[index]!,
  "🧩️extension-modules/" + directory + "/🧾️receipt.json",
]);
const extensionFixedFiles = extensionEntries.filter((entry): entry is string => typeof entry === "string");
const extensionFiles = extensionEntries.flatMap(entry => typeof entry === "string" ? [entry] : [...entry]);

test("the CAD Pages site declares bilingual metadata and keeps its browser assets", () => {
  const ajv = new Ajv({ strict: true }).addSchema(schema);
  const siteValidator = ajv.getSchema(`${schema.$id}#/definitions/Site`)!;
  expect(siteValidator(cad), ajv.errorsText(siteValidator.errors)).toBe(true);
  expect(cad.host).toBe(fixture.host);
  expect(cad.documentStorage).toBe(fixture.documentStorage);
  expect(cad.onDemandRoots).toEqual(fixture.onDemandRoots);
  expect(siteValidator({ ...cad, documentStorage: "site" })).toBe(false);
  expect(siteValidator({ ...cad, onDemandRoots: ["../extension-modules"] })).toBe(false);
  expect(siteValidator({ ...cad, onDemandRoots: ["🧩️extension-modules", "🧩️extension-modules"] })).toBe(false);
  expect(cad.versioned).toEqual(fixture.versioned);
  expect(siteValidator({ ...cad, versioned: {} })).toBe(false);
  expect(siteValidator({ ...cad, versioned: { stableRoots: [] } })).toBe(true);
  expect(siteValidator({ ...cad, versioned: { stableRoots: ["cad-assets", "cad-assets"] } })).toBe(false);
  expect(siteValidator({ ...cad, versioned: { stableRoots: ["🖼️assets"] } })).toBe(true);
  for (const root of fixture.invalidStableRoots) {
    expect(siteValidator({ ...cad, versioned: { stableRoots: [root] } }), root).toBe(false);
  }
  for (const root of fixture.invalidReleaseRoots) {
    expect(siteValidator({ ...cad, versioned: { stableRoots: ["cad-assets"], releaseRoots: [root] } }), root).toBe(false);
  }
  expect(siteValidator({ ...cad, versioned: { stableRoots: ["cad-assets"], releaseRoots: ["cad-assets/🏗️modelDefinitions"] } })).toBe(true);
  expect(cad.panes).toEqual(fixture.panes);
  expect(Object.keys(cad.title)).toEqual(fixture.languages);
  expect(Object.keys(cad.description)).toEqual(fixture.languages);
  expect(cad.requiredFiles).toEqual([...fixture.required, ...fixture.corePairs, ...extensionEntries]);
  for (const path of [...fixture.required, ...fixture.corePairs.flat(), ...extensionEntries, ...fixture.preserved]) {
    expect(staticSiteOmits(cad.omit ?? [], path), path).toBe(false);
  }
  for (const path of fixture.unsafe) {
    expect(siteValidator({ ...cad, requiredFiles: [path] }), path).toBe(false);
    expect(siteValidator({ ...cad, requiredFiles: [[fixture.required[0], path]] }), path).toBe(false);
  }
});

test("a static site receipt can name a lowercase twelve-digit release", () => {
  const ajv = new Ajv({ strict: true }).addSchema(schema);
  const receiptValidator = ajv.getSchema(`${schema.$id}#/definitions/Receipt`)!;
  const receipt = { version: 1, host: fixture.host, files: [] };
  expect(receiptValidator(receipt)).toBe(true);
  expect(receiptValidator({ ...receipt, release: "0123abcdef45" })).toBe(true);
  for (const release of ["0123ABCDEF45", "0123abcdef4", "0123abcdef456", "0123abcdeg45", "0123abcdef45\n", 123456789012]) {
    expect(receiptValidator({ ...receipt, release }), JSON.stringify(release)).toBe(false);
  }
});

test("CAD build admission accepts raw and managed gzip cores and refuses incomplete input", async () => {
  const source = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "cad-pages-"));
  const put = async (path: string, value = "fixture") => {
    const file = join(source, path);
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, value);
  };
  try {
    for (const path of [...fixture.required, ...extensionFiles]) await put(path);
    for (const [raw] of [...fixture.corePairs, ...fixture.extensionCorePairs]) await put(raw!);
    await verifyStaticSiteInputs(source, cad.requiredFiles);
    for (const path of extensionFixedFiles) {
      await rm(join(source, path));
      await expect(verifyStaticSiteInputs(source, cad.requiredFiles)).rejects.toThrow(path);
      await put(path);
    }
    for (const [raw, gzip] of [...fixture.corePairs, ...fixture.extensionCorePairs]) {
      await rm(join(source, raw!));
      await put(gzip!);
    }
    await verifyStaticSiteInputs(source, cad.requiredFiles);

    const extensionCore = fixture.extensionCorePairs[0]!;
    await rm(join(source, extensionCore[1]!));
    await expect(verifyStaticSiteInputs(source, cad.requiredFiles)).rejects.toThrow(extensionCore[0]!);
    await put(extensionCore[0]!);

    const [mainCore] = fixture.corePairs;
    await rm(join(source, mainCore![1]!));
    await expect(verifyStaticSiteInputs(source, cad.requiredFiles)).rejects.toThrow(mainCore![0]!);
    await put(mainCore![1]!);
    const receipt = fixture.required.at(-1)!;
    await put(receipt, "");
    await expect(verifyStaticSiteInputs(source, cad.requiredFiles)).rejects.toThrow(receipt);

    for (const path of fixture.unsafe) {
      await expect(verifyStaticSiteInputs(source, [path])).rejects.toThrow("Invalid static site input path");
    }
  } finally {
    await rm(source, { recursive: true, force: true });
  }
});

test("CAD extension Wasm is admitted and packed for on-demand loading", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "cad-on-demand-"));
  const source = join(root, "distribution"), out = join(root, "packed"), target = join(root, "checkout");
  const core = fixture.extensionCorePairs[0]![0];
  try {
    await mkdir(dirname(join(source, core)), { recursive: true });
    await writeFile(join(source, "index.html"), '<!doctype html><html><head><script type="module" src="/app.js"></script></head><body></body></html>');
    await writeFile(join(source, "app.js"), "export {};");
    await writeFile(join(source, core), new Uint8Array(128));
    await verifyStaticSiteInputs(source, [core]);
    const manifest = await packStaticSite({ source, out, onDemandRoots: cad.onDemandRoots, splitAboveBytes: 64, partBytes: 32 });
    expect(manifest.files).toHaveLength(1);
    expect(manifest.files[0]!.path).toBe("/" + core.split("/").map(encodeURIComponent).join("/"));
    expect(manifest.files[0]!.load).toBe("on-demand");
    await mkdir(target, { recursive: true });
    await mkdir(join(target, ".git"));
    await writeFile(join(target, "CNAME"), fixture.host);
    const receipt = await publishStaticSite({ source: out, target, site: { host: cad.host, panes: cad.panes, name: cad.name, title: cad.title, description: cad.description, image: cad.image, imageAlt: cad.imageAlt, requiredFiles: ["index.html"] }, image: new Uint8Array([137, 80, 78, 71]), dryRun: true });
    const partPath = manifest.files[0]!.parts[0]!.path.slice(1);
    expect(receipt.files.some(file => file.path === partPath)).toBe(true);
    await rm(join(source, core));
    await expect(packStaticSite({ source, out: join(root, "missing-root"), onDemandRoots: cad.onDemandRoots, splitAboveBytes: 64, partBytes: 32 })).rejects.toThrow("Invalid or missing program core root");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("the CAD packer permits an independent source and refuses overlapping roots", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "cad-pack-paths-"));
  const checkout = join(root, "cad-pages");
  const distribution = checkout + ".packed";
  const nested = join(distribution, "nested");
  try {
    await mkdir(checkout);
    await mkdir(nested, { recursive: true });
    const admitted = await resolveStaticSiteDirectories(distribution, checkout);
    expect(admitted.distribution.endsWith("cad-pages.packed")).toBe(true);
    expect(admitted.checkout.endsWith("cad-pages")).toBe(true);
    for (const [source, target] of [[checkout, checkout], [distribution, nested], [nested, distribution]]) {
      await expect(resolveStaticSiteDirectories(source!, target!)).rejects.toThrow("Source and checkout must be separate folders");
    }
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
