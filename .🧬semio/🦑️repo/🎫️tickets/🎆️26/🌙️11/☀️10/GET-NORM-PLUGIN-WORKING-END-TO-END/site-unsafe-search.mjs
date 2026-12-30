// 🔦️ Unsafe cases in one browser: each case's edits, then the checks window wheeled down as a visitor would, printing every row the pattern matches with its own status, explanation, numbers and limit: node site-unsafe-search.mjs <url> <shot folder> <index=pattern …>
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const { chromium } = await import("playwright");
const [url, shots, ...cases] = process.argv.slice(2);
const harness = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "site-round-recheck.js"), "utf8");
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
const head = /^[✗?✓∅⚠] /;
for (const [index, pattern] of cases.map(text => [Number(text.slice(0, text.indexOf("="))), new RegExp(text.slice(text.indexOf("=") + 1), "i")])) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 2400 }, locale: "en-US" }), page = await context.newPage();
  try {
    await page.goto(`${url}/#din4108`);
    await page.waitForTimeout(2000);
    await page.evaluate(harness);
    const made = await Promise.race([page.evaluate(index => window.round.unsafe([], index), index), new Promise((_, fail) => setTimeout(() => fail(Error("no result in 8 minutes")), 480000))]);
    console.log(`## ${index} ${made.results[0].row}\n  done ${made.results[0].done.join(" · ")}`);
    await page.waitForTimeout(12000);
    await page.screenshot({ path: join(shots, `case-${index}.png`) });
    const checks = page.frameLocator("iframe").locator('[data-surface-window-id$="-checks"]').first(), area = await checks.boundingBox(), found = new Map();
    await page.mouse.move(area.x + area.width / 2, area.y + area.height / 2);
    for (let step = 0, still = 0, last = ""; step < 70 && still < 4; step++) {
      const rows = (await checks.locator("[role=treeitem]").allInnerTexts()).map(text => text.replace(/[▚▒┃░█]+/g, " ").replace(/\s+/g, " "));
      for (const [i, row] of rows.entries()) {
        if (!head.test(row) || !pattern.test(row)) continue;
        const end = rows.findIndex((next, j) => j > i && head.test(next)), block = rows.slice(i + 1, end < 0 ? i + 9 : end).filter(line => /^(Status|Explanation|Computed|Limit)/.test(line)).map(line => line.slice(0, 400));
        if (block.length >= (found.get(row)?.length ?? 0)) found.set(row, block);
      }
      still = rows.join() === last ? still + 1 : 0;
      last = rows.join();
      await page.mouse.wheel(0, 250);
      await page.waitForTimeout(1800);
    }
    for (const [row, block] of found) console.log(`  row ${row.slice(0, 230)}\n${block.map(line => `      ${line}`).join("\n")}`);
    if (!found.size) console.log("  no row matched");
  } catch (error) {
    console.log(`## ${index} ERROR ${error.message.split("\n")[0]}`);
  }
  await context.close().catch(() => {});
}
await browser.close();
