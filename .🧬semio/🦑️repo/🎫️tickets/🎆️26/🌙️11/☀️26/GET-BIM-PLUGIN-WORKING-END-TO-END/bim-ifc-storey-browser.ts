import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "./bim-editor-driver.ts";
import { readMountedIfcModelV1 } from "./bim-mounted-ifc-model.ts";
import { verifyIfcStoreyModelV1 } from "./bim-ifc-storey-model.ts";
import spec from "./bim-ifc-storey-spec.ts";

/** 🌐 Imports the three exact placement fixtures through the mounted editor in both languages. */
export async function ifcStoreyBrowserV1(origin: string, output: string, component: string, sourceRoot: string) {
  assert.match(component, /^[a-f0-9]{64}$/u);
  const fixtures = await Promise.all(spec.fixtures.map(async fixture => {
    const bytes = await readFile(join(sourceRoot, spec.fixtureRoot, fixture.file));
    assert.equal(Bun.SHA256.hash(bytes, "hex"), fixture.sha256, "Immutable IFC fixture differs");
    return { ...fixture, source: new TextDecoder("utf-8", { fatal: true }).decode(bytes) };
  }));
  const results = [];
  for (const language of ["en", "de"] as const) {
    for (const fixture of fixtures) {
      console.log("[BIM] IFC Storey import " + language + " " + fixture.kind);
      const folder = join(output, language + "-" + fixture.kind);
      await mkdir(folder);
      const { browser, page, errors } = await launchEditorPage(language);
      try {
        const driver = createDriver(page, origin, folder, language);
        const model = await readMountedIfcModelV1(driver, fixture.file, fixture.source);
        results.push({ language, fixture: fixture.kind, measurements: verifyIfcStoreyModelV1(model) });
        assert.deepEqual(errors, []);
      } finally {
        await browser.close();
      }
    }
  }
  await writeFile(join(output, "ifc-storey-result.json"), JSON.stringify({ component, results }) + "\n", { flag: "wx" });
}

if (import.meta.main) {
  const { BIM_SMOKE_URL: origin, BIM_SMOKE_OUTPUT_DIR: output, BIM_SMOKE_COMPONENT_SHA256: component, BIM_SOURCE_ROOT: sourceRoot } = process.env;
  assert.ok(origin && output && component && sourceRoot && process.env.BIM_COMPACT_SITE === "1", "Expected sealed BIM candidate and immutable source");
  await ifcStoreyBrowserV1(origin, output, component, sourceRoot);
}
