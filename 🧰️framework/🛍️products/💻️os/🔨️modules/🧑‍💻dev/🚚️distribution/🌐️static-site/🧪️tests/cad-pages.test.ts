import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { staticSiteOmits, type StaticSite } from "../🟦️.ts";
import { resolveStaticSiteDirectories } from "../🏃️execution/🟦️.ts";
import { verifyStaticSiteInputs } from "../🎛️sites/🟦️.ts";
import sites from "../🎛️sites/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/cad-pages.json" with { type: "json" };

const cad = sites.cad as StaticSite;

test("the CAD Pages site declares bilingual metadata and keeps its browser assets", () => {
  const ajv = new Ajv({ strict: true }).addSchema(schema);
  const siteValidator = ajv.getSchema(`${schema.$id}#/definitions/Site`)!;
  expect(siteValidator(cad), ajv.errorsText(siteValidator.errors)).toBe(true);
  expect(cad.host).toBe(fixture.host);
  expect(cad.documentStorage).toBe(fixture.documentStorage);
  expect(siteValidator({ ...cad, documentStorage: "site" })).toBe(false);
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
  expect(cad.requiredFiles).toEqual([...fixture.required, ...fixture.corePairs]);
  for (const path of [...fixture.required, ...fixture.corePairs.flat(), ...fixture.preserved]) {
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
    for (const path of fixture.required) await put(path);
    for (const [raw] of fixture.corePairs) await put(raw!);
    await verifyStaticSiteInputs(source, cad.requiredFiles);
    for (const [raw, gzip] of fixture.corePairs) {
      await rm(join(source, raw!));
      await put(gzip!);
    }
    await verifyStaticSiteInputs(source, cad.requiredFiles);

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
