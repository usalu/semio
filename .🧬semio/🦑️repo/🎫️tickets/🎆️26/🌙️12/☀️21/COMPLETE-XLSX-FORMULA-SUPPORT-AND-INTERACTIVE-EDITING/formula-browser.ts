/** 🧮️ Exercises formula completion against a running standalone XLSX editor in both locales. */
import assert from "node:assert/strict";
import { join } from "node:path";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { session } from "../../☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/xlsx-window-model-harness.ts";

const url = process.env.XLSX_PANE_URL ?? "http://localhost:6272/";
for (const locale of ["en", "de"] as const) {
  const out = join(import.meta.dir, "🗑️generated", "formula-browser", locale);
  const s = await session(locale, url, out);
  try {
    await s.boot();
    const inputFile = join(out, "input.xlsx");
    const make = spawnSync("repo", ["tools", "exec", "--light", "uv", "--", "run", "-q", "--no-project", "--with", "openpyxl", "python", "-I", join(import.meta.dir, "formula-browser-fixture.py"), inputFile], { encoding: "utf8" });
    assert.equal(make.status, 0, make.stderr || make.stdout);
    const opened = await s.openViaPicker(readFileSync(inputFile), "formula-input.xlsx");
    assert(opened.opened.length > 0, `local workbook opened: ${JSON.stringify(opened.notes)}`);
    const windows = s.page.locator(opened.opened.map(id => `[data-slot="window"][id=${JSON.stringify(id)}]`).join(","));
    const grid = windows.getByRole("grid").first();
    assert(await s.waitFor(120_000, () => grid.isVisible()));
    const field = (cell: string) => grid.locator(`[data-table-cell-id$="!${cell}"] input`).first();
    const listLabel = locale === "de" ? "Funktionsvorschläge" : "Function suggestions";
    const hintLabel = locale === "de" ? "Funktionsargumente" : "Function arguments";
    const a = field("A1"); await a.click(); await a.fill("=SU");
    assert(await s.waitFor(10_000, () => s.page.getByRole("listbox", { name: listLabel }).isVisible()));
    await a.press("ArrowDown"); await a.press("Enter"); assert.equal(await a.inputValue(), "=SUM(");
    assert(await s.page.getByRole("status", { name: hintLabel }).isVisible());
    const preview = (value: string) => s.page.getByText(`${locale === "de" ? "Vorschau" : "Preview"}: ${value}`, { exact: true });
    await a.pressSequentially("1,2)");
    assert(await s.waitFor(60_000, () => preview("3").isVisible()));
    await a.fill("=SUM(1,3)");
    assert(!(await preview("3").isVisible().catch(() => false)), "old preview is hidden immediately when the draft changes");
    assert(await s.waitFor(60_000, () => preview("4").isVisible()));
    await a.fill("=SUM(1,2)");
    assert(await s.waitFor(60_000, () => preview("3").isVisible()));
    await a.press("Enter");
    assert(await s.waitFor(60_000, async () => (await a.getAttribute("data-draft-dirty")) === null));
    const b = field("B1"); await b.click(); await b.fill("=AV");
    const option = s.page.getByRole("option", { name: "AVERAGE", exact: true });
    assert(await s.waitFor(10_000, () => option.isVisible())); await option.click();
    assert.equal(await b.inputValue(), "=AVERAGE("); await b.pressSequentially("2,4)"); await b.press("Enter");
    assert(await s.waitFor(60_000, async () => (await b.getAttribute("data-draft-dirty")) === null));
    const saved = await s.download(async () => { await s.clickAction("saveArtifactFile"); }, join(out, "formulas.xlsx"));
    assert(saved.ok, "workbook download");
    const oracle = spawnSync("repo", ["tools", "exec", "--light", "uv", "--", "run", "-q", "--no-project", "--with", "openpyxl", "python", "-I", join(import.meta.dir, "formula-browser-oracle.py"), saved.path], { encoding: "utf8" });
    assert.equal(oracle.status, 0, oracle.stderr || oracle.stdout);
    assert.deepEqual(s.faults, []);
    console.log(`PASS ${locale}: keyboard, pointer, argument hint and persisted formulas`);
  } finally { await s.browser.close(); }
}
