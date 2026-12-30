import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { parseNormsSiteCatalogV1 } from "../🔨️modules/🧾️site-catalog/🟦️.ts";
import { downloadNormsCores } from "../🔨️modules/⏳️core-download/🟦️.ts";
import { NORMS_SITE_POLICY, normsSiteFindings } from "../🔨️modules/🔍️site-check/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/core-layout.json" with { type: "json" };

test("the downloaded catalog rejects invalid core locations before requesting a core", async () => {
  const oracle = new Ajv().compile(schema.definitions.Catalog);
  expect(oracle(fixture.valid)).toBe(true);
  expect(parseNormsSiteCatalogV1(fixture.valid)).toEqual(fixture.valid);
  const module = fixture.valid.modules[0]!;
  for (const path of fixture.invalidPaths) {
    const invalid = { ...fixture.valid, modules: [{ ...module, files: [{ ...module.files[0]!, path }] }] };
    expect(oracle(invalid)).toBe(false);
    let requests = 0;
    const request = (async () => { requests++; return Response.json(invalid); }) as typeof fetch;
    await expect(downloadNormsCores("https://norms.semio-tech.com/", [module.pluginId], new AbortController().signal, () => {}, request)).rejects.toThrow("Invalid Norms site catalog");
    expect(requests).toBe(1);
  }
  expect(() => parseNormsSiteCatalogV1({ ...fixture.valid, modules: [module, module] })).toThrow("Invalid Norms site catalog");
  expect(() => parseNormsSiteCatalogV1({ ...fixture.valid, modules: [module, { ...module, pluginId: "norm-other" }] })).toThrow("Invalid Norms site catalog");
  expect(() => parseNormsSiteCatalogV1({ ...fixture.valid, modules: [{ ...module, files: [...module.files, ...module.files] }] })).toThrow("Invalid Norms site catalog");
});

test("a linked site directory never supplies a published resource", () => {
  const directory = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "ns-"));
  const root = join(directory, "site"), outside = join(directory, "outside");
  try {
    mkdirSync(root);
    mkdirSync(outside);
    writeFileSync(join(outside, "asset.js"), "export {};");
    symlinkSync(outside, join(root, "assets"), "junction");
    writeFileSync(join(root, "index.html"), '<script src="assets/asset.js"></script>');
    expect(normsSiteFindings(root, { ...NORMS_SITE_POLICY, requiredFiles: ["index.html"] })).toEqual([
      "assets: not a regular file",
      "index.html: missing assets/asset.js",
    ]);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test("the publication checker reports malformed, missing and escaped resources", () => {
  const directory = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "ns-"));
  const root = join(directory, "site"), route = join(root, "🔌️plugin-modules");
  try {
    mkdirSync(route, { recursive: true });
    writeFileSync(join(directory, "outside.js"), "export {};");
    writeFileSync(join(root, "index.html"), `<script src="${fixture.malformedReference}"></script><script src="${fixture.outsideReference}"></script>`);
    writeFileSync(join(route, "🧾️catalog.json"), "{");
    const findings = normsSiteFindings(root, { ...NORMS_SITE_POLICY, requiredFiles: ["index.html"] });
    expect(findings).toContain(`index.html: invalid resource URL ${fixture.malformedReference}`);
    expect(findings).toContain(`index.html: missing ${fixture.outsideReference}`);
    expect(findings).toContain("🔌️plugin-modules/🧾️catalog.json: invalid catalog");
  } finally { rmSync(directory, { recursive: true, force: true }); }
});
