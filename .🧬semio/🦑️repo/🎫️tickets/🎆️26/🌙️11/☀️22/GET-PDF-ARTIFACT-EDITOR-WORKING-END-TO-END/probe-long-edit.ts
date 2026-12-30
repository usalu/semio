import { join } from "node:path";
import type { Browser } from "playwright";
import { fixtures, out, runSteps, session } from "./journey-kit.ts";

/** 🔬️ What the page canvas of the 120-page PDF shows while an edit, a page turn and a zoom settle: its size and dark pixel count over time.
 * Usage: `PDF_PANE_URL=<address> sh run-one.sh <name> probe-long-edit [open paged]`.
 * @see ./sweep-timings.ts */
const long = join(fixtures, "timing", "long.pdf");
const mod = process.platform === "darwin" ? "Meta" : "Control";

async function probe(browser: Browser, step: string) {
  const pane = await session(browser, "en-US", step);
  const page = pane.page;
  const started = performance.now();
  const say = (text: string) => console.log(`PROBE ${step} ${Math.round(performance.now() - started)} ${text}`);
  page.on("console", message => { if (message.type() === "error" || message.type() === "warning") say(`console ${message.text().slice(0, 300)}`); });
  const canvas = () => page.evaluate(() => [...document.querySelectorAll<HTMLCanvasElement>(".semio-canvas-2d-host canvas")].map(node => {
    const data = node.getContext("2d")?.getImageData(0, 0, node.width, node.height).data;
    let dark = 0, white = 0, hash = 0;
    if (data) for (let i = 0; i < data.length; i += 4) { const sum = data[i]! + data[i + 1]! + data[i + 2]!; if (data[i + 3]! > 200 && sum < 200) dark++; if (sum > 750) white++; hash = (hash * 31 + sum) | 0; }
    const box = node.getBoundingClientRect();
    return `${node.width}x${node.height}@${Math.round(box.x)},${Math.round(box.y)} dark=${dark} white=${white} hash=${hash}`;
  }).join(" | "));
  const watch = async (label: string, seconds: number) => {
    let last = "";
    for (const deadline = performance.now() + seconds * 1000; performance.now() < deadline; await page.waitForTimeout(100)) {
      const now = await canvas();
      if (now !== last) say(`${label} ${now}`);
      last = now;
    }
    await page.screenshot({ path: join(out, `${step}-${label}.png`) });
  };
  await pane.open(long, 300_000);
  await watch("opened", 8);
  if (step === "paged") {
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    for (let next = 2; next <= 120; next++) { await page.keyboard.press("PageDown"); await page.waitForTimeout(120); }
    await watch("last", 30);
    for (let next = 119; next >= 1; next--) await page.keyboard.press("PageUp");
    await watch("first", 30);
    await page.keyboard.press(`${mod}+=`);
    await watch("zoomed", 10);
    await page.keyboard.press(`${mod}+0`);
    await watch("unzoomed", 10);
  }
  await pane.press("insert-text");
  if (await page.locator('[id$="action.insertText.arg.page.input"], [id^="command."][id$=".insert-text.arg.page"]').count() === 0) await pane.press("insert-text");
  for (const [key, entry] of Object.entries({ page: "1", x: "200", y: "700", text: "TIMED EDIT", height: "36" })) await (await pane.field("insert-text", key)).fill(entry);
  await watch("form", 3);
  await pane.submit("insert-text");
  await watch("edited", 90);
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.keyboard.press(`${mod}+=`);
  await watch("zoom-after", 20);
  await page.keyboard.press("PageDown");
  await watch("turn-after", 20);
  await page.keyboard.press("PageUp");
  await watch("back-after", 20);
}

const only = process.argv.slice(2);
await runSteps(only.length ? only : ["paged"], { open: browser => probe(browser, "open"), paged: browser => probe(browser, "paged") });
