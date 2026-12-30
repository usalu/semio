/** 🌳 Checks the current sheet navigator's accessibility using axe and Chromium. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import axe from "axe-core";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Tree } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🟦️.tsx";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import fixture from "./xlsx-sheet-tree-accessibility.json";

process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());
const osPackage = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json");
const { chromium } = createRequire(osPackage)("playwright") as typeof import("playwright");
const browser = await chromium.launch({ timeout: 20_000 });
try {
  const page = await browser.newPage();
  const failures = [];
  for (const labels of fixture.cases) {
    const markup = renderToStaticMarkup(<Tree label={labels.tree} sections={[{
      id: "sheets",
      label: labels.section,
      defaultOpen: true,
      items: [
        { id: "sheet-id", label: labels.sheet, ariaLabel: labels.sheet, onClick() {}, control: <button type="button">{labels.remove}</button> },
        { id: "new-sheet", label: labels.create, ariaLabel: labels.create, control: <button type="button">{labels.add}</button> },
      ],
    }]} />);
    await page.setContent(`<!doctype html><html lang="${labels.locale}"><head><title>Sheet tree</title></head><body>${markup}</body></html>`);
    await page.addScriptTag({ content: axe.source });
    const violations = await page.evaluate(async rules => {
      const result = await window.axe.run({ runOnly: { type: "rule", values: rules } });
      return result.violations.map(rule => ({
        rule: rule.id,
        nodes: rule.nodes.map(node => ({ target: node.target, html: node.html, detail: node.failureSummary })),
      }));
    }, fixture.rules);
    console.log(JSON.stringify({ locale: labels.locale, violations }));
    failures.push(...violations);
    for (const name of [labels.remove, labels.add]) assert(await page.getByRole("button", { name, exact: true }).isVisible(), name);
    for (const name of [`${labels.sheet} ${labels.remove}`, `${labels.create} ${labels.add}`]) {
      assert(await page.getByRole("treeitem", { name, exact: true }).isVisible(), name);
    }
  }
  assert.deepEqual(failures, [], "the current sheet tree violates an accessibility rule");
} finally {
  await browser.close();
}
