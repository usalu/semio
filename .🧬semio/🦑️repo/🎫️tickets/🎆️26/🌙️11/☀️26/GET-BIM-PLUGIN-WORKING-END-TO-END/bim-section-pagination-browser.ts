import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "./bim-editor-driver.ts";
import { sectionPaginationMountedAcceptanceV1 } from "./bim-section-pagination-mounted.ts";

const languages = ["en", "de"] as const;

/** 🌐 Executes the scoped scenario in two fresh browser sessions under the governed acceptance runner. */
export async function sectionPaginationBrowserV1(origin: string, output: string, component: string) {
  assert.match(component, /^[a-f0-9]{64}$/u);
  const results: Array<{ language: typeof languages[number]; view: string; targets: number }> = [];
  for (const language of languages) {
    const folder = join(output, language);
    await mkdir(folder);
    const { browser, page, errors } = await launchEditorPage(language);
    try {
      const driver = createDriver(page, origin, folder, language);
      const result = await sectionPaginationMountedAcceptanceV1(driver);
      assert.deepEqual(errors, [], "Section pagination browser reported page errors");
      results.push({ language, ...result });
    } finally { await browser.close(); }
  }
  await writeFile(join(output, "section-pagination-result.json"), JSON.stringify({ component, results }, null, 2) + "\n", { flag: "wx" });
}

if (import.meta.main) {
  const { BIM_SMOKE_URL: origin, BIM_SMOKE_OUTPUT_DIR: output, BIM_SMOKE_COMPONENT_SHA256: component } = process.env;
  assert.ok(origin && output && component && process.env.BIM_COMPACT_SITE === "1", "Expected a prepared compact BIM candidate scenario");
  await sectionPaginationBrowserV1(origin, output, component);
}
