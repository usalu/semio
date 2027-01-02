import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "./bim-editor-driver.ts";
import { ifcSlabPlacementV1 } from "./bim-ifc-slab-placement-fixture.ts";
import { verifyIfcSlabPlacementV1 } from "./bim-ifc-slab-placement-model.ts";
import { readMountedIfcModelV1 } from "./bim-mounted-ifc-model.ts";

/** 🌐 Checks upward and downward IFC slabs after real mounted import in both locales. */
export async function ifcSlabPlacementBrowserV1(origin: string, output: string, component: string) {
  assert.match(component, /^[a-f0-9]{64}$/u);
  const results: Array<{ language: "en" | "de"; slabs: number }> = [];
  for (const language of ["en", "de"] as const) {
    const folder = join(output, language);
    await mkdir(folder);
    const { browser, page, errors } = await launchEditorPage(language);
    try {
      const model = await readMountedIfcModelV1(createDriver(page, origin, folder, language), "ifc-slab-placement.ifc", ifcSlabPlacementV1);
      results.push({ language, ...verifyIfcSlabPlacementV1(model) });
      assert.deepEqual(errors, [], "IFC slab placement browser reported page errors");
    } finally { await browser.close(); }
  }
  await writeFile(join(output, "ifc-slab-placement-result.json"), JSON.stringify({ component, results }, null, 2) + "\n", { flag: "wx" });
}

if (import.meta.main) {
  const { BIM_SMOKE_URL: origin, BIM_SMOKE_OUTPUT_DIR: output, BIM_SMOKE_COMPONENT_SHA256: component } = process.env;
  assert.ok(origin && output && component && process.env.BIM_COMPACT_SITE === "1", "Expected a prepared compact BIM candidate scenario");
  await ifcSlabPlacementBrowserV1(origin, output, component);
}
