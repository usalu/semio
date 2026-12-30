/** 📜 Locates and measures the live worksheet's vertical scroll owner. */
import assert from "node:assert/strict";
import { inBrowser, target } from "./xlsx-user-grid.ts";
import { rowCells, workbook } from "./xlsx-user-workbook.ts";
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";

const [url, receipt, out] = process.argv.slice(2);
assert(url && receipt && out, "provide the URL, receipt and output directory");
target.url = url;
await verifyServedReceipt(url, receipt);
try {
  await inBrowser(async j => {
    const sheet = "Speed";
    const bytes = workbook([{ name: sheet, cells: rowCells(Array.from({ length: 100 }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]);
    await j.open(bytes, "Scroll probe.xlsx", sheet, { A1: "0" });
    const describe = () => j.scroller(sheet).evaluate(element => {
      const nodes = [];
      for (let node: Element | null = element; node && nodes.length < 14; node = node.parentElement) {
        const { display, overflowY, flex, minHeight, maxHeight } = getComputedStyle(node);
        nodes.push({ slot: node.getAttribute("data-slot"), role: node.getAttribute("role"), id: node.id, display, overflowY, flex, minHeight, maxHeight, content: node.scrollHeight, client: node.clientHeight, offset: node.scrollTop });
      }
      const root = element.closest('[role="grid"]');
      const mounted = [...element.querySelectorAll('[data-table-row-index]')].map(row => row.getAttribute("data-table-row-index"));
      return { rows: root?.getAttribute("aria-rowcount"), mounted, nodes };
    });
    const report = { initial: await describe(), afterWheel: null as Awaited<ReturnType<typeof describe>> | null };
    await j.scroller(sheet).hover();
    await j.page.mouse.wheel(0, 400);
    await j.page.waitForTimeout(1000);
    report.afterWheel = await describe();
    await Bun.write(`${out}/owner.json`, JSON.stringify(report, null, 2) + "\n");
    console.log(JSON.stringify(report));
  })("en", "scroll-owner", out);
} finally {
  await verifyServedReceipt(url, receipt);
}
