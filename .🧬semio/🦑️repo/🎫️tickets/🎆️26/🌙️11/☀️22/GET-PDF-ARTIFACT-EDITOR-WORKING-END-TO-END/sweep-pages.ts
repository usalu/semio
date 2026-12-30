import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, fixtures, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

/** 📚️ Page turns and thumbnails of the 120-page file: forty turns, each timed until the page number shows, then the thumbnail strip scrolled to its end.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file>` from the repo root.
 * @see ./batch2-oracle.py */
const path = join(fixtures, "timing", "long.pdf");
if (!await Bun.file(path).exists() && Bun.spawnSync([...python, join(import.meta.dir, "batch2-oracle.py"), "timing-fixtures", join(fixtures, "timing")]).exitCode !== 0) throw new Error("fixtures failed");

async function long(browser: Browser) {
  const pane = await session(browser, "en-US", "pages-long");
  const count = () => pane.page.evaluate(() => (document.querySelector('[data-ui-node-key="pdf-view-page-count"]')?.textContent ?? "").trim());
  try {
    await pane.open(path, 300_000);
    await pane.page.waitForTimeout(5000);
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await pane.page.waitForTimeout(3000);
    await pane.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    const times: number[] = [];
    for (let page = 2; page <= 41; page++) {
      const before = JSON.stringify(await pane.canvasHash()), started = performance.now();
      await pane.page.keyboard.press("PageDown");
      while (performance.now() - started < 20_000 && !((await count()).startsWith(`${page} `) && JSON.stringify(await pane.canvasHash()) !== before)) await pane.page.waitForTimeout(30);
      times.push(Math.round(performance.now() - started));
    }
    const sorted = [...times].sort((a, b) => a - b), at = await count();
    verdicts.push({ step: "forty page turns in the 120-page file each show the next page", pass: at.startsWith("41 ") && sorted.at(-1)! < 20_000, evidence: { at, medianMs: sorted[20], p95Ms: sorted[37], worstMs: sorted.at(-1) } });
    console.log(`TIMING turns ${JSON.stringify({ medianMs: sorted[20], p95Ms: sorted[37], worstMs: sorted.at(-1) })}`);
    await pane.shot("pages-turned");
    await pane.showTab("pdf.thumbnails");
    let last = 0, still = 0, started = performance.now();
    while (still < 6 && performance.now() - started < 240_000) {
      const found = await pane.page.locator('[id="pdf.thumbnails"]').first().evaluate(node => {
        for (const element of [node, ...node.querySelectorAll("*"), node.parentElement]) if (element && element.scrollHeight > element.clientHeight + 4) element.scrollTop += element.clientHeight * 0.8;
        return Math.max(0, ...[...(node.textContent ?? "").matchAll(/Page (\d+) \//gu)].map(match => Number(match[1])));
      });
      still = found <= last ? still + 1 : 0;
      last = Math.max(last, found);
      await pane.page.waitForTimeout(600);
    }
    const pictures = await pane.page.locator('[id="pdf.thumbnails"] canvas, [id="pdf.thumbnails"] img, [id="pdf.thumbnails"] svg[viewBox]').count();
    await pane.shot("pages-thumbnails-end");
    verdicts.push({ step: "the thumbnail strip reaches page 120 with pictures", pass: last === 120 && pictures > 0, evidence: { lastListed: last, picturesInView: pictures, seconds: Math.round((performance.now() - started) / 1000) } });
    consoleVerdict("pages long", pane);
  } finally { await pane.context.close(); }
}

await runSteps(["long"], { long });
