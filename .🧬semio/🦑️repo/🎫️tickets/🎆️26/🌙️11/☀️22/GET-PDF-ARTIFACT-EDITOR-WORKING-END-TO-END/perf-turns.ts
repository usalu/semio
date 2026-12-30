import { join } from "node:path";
import type { Browser, Page } from "playwright";
import { fixtures, out, runSteps, session } from "./journey-kit.ts";

/** 🔬️ Page turns of the 120-page PDF: one turn and a burst of ten, traced, with what the page canvas shows at every animation frame and the longest the canvas was blank.
 * Usage: `PDF_PANE_URL=<address> PDF_BROWSER_SLOTS=4 sh run-one.sh <name> perf-turns`; then `python3 perf-read.py 🗑️generated/<name> turn burst`.
 * @see ./perf-profile.ts */
const long = join(fixtures, "timing", "long.pdf");
const categories = ["-*", "devtools.timeline", "disabled-by-default-devtools.timeline", "disabled-by-default-v8.cpu_profiler", "v8.execute", "toplevel", "blink.user_timing", "__metadata"];

/** 🎨️ Records per animation frame which marker colour the page canvas shows: 0 to 3, `b` for a canvas without one, `x` for no canvas. */
const watch = (page: Page) => page.evaluate(() => {
  const log: [number, string][] = [];
  Object.assign(window, { __shown: log });
  const read = () => {
    const canvas = document.querySelector<HTMLCanvasElement>(".semio-canvas-2d-host canvas");
    const context = canvas?.getContext("2d");
    let found = "x";
    if (canvas && context && canvas.width >= 200) {
      found = "b";
      const data = context.getImageData(0, 0, canvas.width, canvas.height).data;
      for (let i = 0, row = canvas.width * 4; i < data.length; i += 16) {
        const r = data[i]!, g = data[i + 1]!, b = data[i + 2]!;
        const colour = r > 240 && g < 20 && b < 20 ? "0" : r < 20 && g > 185 && g < 225 && b < 20 ? "1" : r < 20 && g < 20 && b > 240 ? "2" : r > 240 && g < 20 && b > 240 ? "3" : "";
        if (colour && data[i + 4] === r && data[i + row] === r) { found = colour; break; }
      }
    }
    if (log.at(-1)?.[1] !== found) log.push([Math.round(performance.now()), found]);
    requestAnimationFrame(read);
  };
  requestAnimationFrame(read);
});

async function measure(browser: Browser) {
  const pane = await session(browser, "en-US", "turns");
  const page = pane.page;
  const evidence: Record<string, unknown> = {};
  await pane.open(long, 300_000);
  await page.waitForTimeout(8000);
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await watch(page);
  await page.waitForTimeout(500);
  await browser.startTracing(page, { categories, path: join(out, "trace.json") });
  const run = async (name: string, presses: number, wanted: string) => {
    const from = await page.evaluate(label => { console.timeStamp(`begin:${label}`); (window as unknown as { __shown: unknown[] }).__shown.splice(0, Math.max(0, (window as unknown as { __shown: unknown[] }).__shown.length - 1)); return performance.now(); }, name);
    for (let press = 0; press < presses; press++) await page.keyboard.press("PageDown");
    let settled = 0;
    for (const deadline = Date.now() + 120_000; Date.now() < deadline && settled < 30; await page.waitForTimeout(100)) {
      const last = await page.evaluate(() => (window as unknown as { __shown: [number, string][] }).__shown.at(-1));
      settled = last?.[1] === wanted && await page.evaluate(() => performance.now()) - last[0] > 400 ? settled + 10 : 0;
    }
    const log = await page.evaluate(label => { console.timeStamp(`end:${label}`); return (window as unknown as { __shown: [number, string][] }).__shown.slice(); }, name);
    const changes = log.slice(1).map(([at, what]) => `${Math.round(at - from)}:${what}`);
    evidence[name] = { presses, firstChangeMs: log[1] ? Math.round(log[1][0] - from) : null, lastChangeMs: Math.round((log.at(-1)?.[0] ?? from) - from), arrived: log.at(-1)?.[1] === wanted, changes };
    await page.waitForTimeout(3000);
  };
  try {
    await run("turn", 1, "1");
    await run("turnAgain", 1, "2");
    await run("burst", 10, "0");
  } finally {
    await browser.stopTracing();
    await Bun.write(join(out, "turns.json"), JSON.stringify(evidence, null, 1));
    console.log(`TURNS ${JSON.stringify(evidence)}`);
    await pane.context.close();
  }
}

await runSteps(["turns"], { turns: measure });
