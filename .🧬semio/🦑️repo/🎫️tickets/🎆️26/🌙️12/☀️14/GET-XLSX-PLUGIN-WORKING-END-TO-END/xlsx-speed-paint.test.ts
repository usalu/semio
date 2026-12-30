/** 🖼 Exercises the timed cell probe after the browser replaces a worksheet row. */
import assert from "node:assert/strict";
import "./xlsx-window-model-harness.ts";
import { readSpeedCellPaintV1 } from "./xlsx-speed-paint.ts";
import rows from "./xlsx-speed-paint.json";

const { chromium } = await import("playwright");
const browser = await chromium.launch();
try {
  for (const { sheet, row, column, before, after, decoy, badge } of rows) {
    const page = await browser.newPage();
    try {
      const rowMarkup = (text: string) => `<div role="row" data-table-row-index="${row}"><div role="gridcell" data-table-column-index="${column}">${text}</div></div>`;
      await page.setContent(`<div role="grid" aria-label="${sheet}" aria-hidden="true">${rowMarkup(decoy)}</div><div role="grid" aria-label="${sheet}">${rowMarkup(before)}</div>`);
      const active = page.getByRole("grid", { name: sheet, exact: true }).getByRole("gridcell");
      assert.equal(await active.innerText(), before);
      const query = { sheet, row, column, wanted: after };
      assert.equal(await page.evaluate(readSpeedCellPaintV1, query), false);
      const started = await page.evaluate(() => performance.now());
      await active.evaluate((cell, { after, badge }) => {
        const original = cell.closest("[role=row]")!;
        const next = original.cloneNode(true) as Element;
        next.querySelector("[role=gridcell]")!.innerHTML = after + '<span class="sr-only">' + badge + '</span>';
        original.replaceWith(next);
      }, { after, badge });
      const paint = await page.waitForFunction(readSpeedCellPaintV1, query, { timeout: 1_000 });
      assert((await paint.jsonValue()) >= started);
      assert((await active.ariaSnapshot()).includes(after));
    } finally { await page.close(); }
  }
  console.log(`${rows.length} real browser replacements measured against the visible cell`);
} finally { await browser.close(); }
