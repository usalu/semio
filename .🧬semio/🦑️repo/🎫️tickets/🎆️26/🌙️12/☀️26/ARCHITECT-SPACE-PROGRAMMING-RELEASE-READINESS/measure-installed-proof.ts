import assert from "node:assert/strict";
import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6043");
assert.equal(origin.hostname, "127.0.0.1");
const browser = await launchAcceptanceBrowserV1();
try {
  const page = await browser.newPage({ locale: "en-GB", viewport: { width: 1440, height: 900 } });
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  const graph = page.locator('[data-surface-window-kind-id="architect-graph"] [data-graph-outline-node]').first();
  const elapsed = (since: number) => Math.round(performance.now() - since);
  const measure = async (label: string, navigate: () => Promise<unknown>) => {
    const started = performance.now();
    await navigate();
    const documentMs = elapsed(started);
    await page.locator("[data-shell-id][data-shell-ready]").first().waitFor({ timeout: 60000 });
    const shellMs = elapsed(started);
    await graph.waitFor({ timeout: 60000 });
    const graphMs = elapsed(started);
    const resources = await page.evaluate(() => performance.getEntriesByType("resource")
      .map(entry => entry as PerformanceResourceTiming)
      .reduce((state, entry) => ({ count: state.count + 1, bytes: state.bytes + entry.transferSize }), { count: 0, bytes: 0 }));
    console.log(JSON.stringify({ label, documentMs, shellMs, graphMs, resources }));
  };
  await measure("empty browser context", () => page.goto(new URL("/?example=demo", origin).href, { waitUntil: "domcontentloaded" }));
  await measure("same-context reload", () => page.reload({ waitUntil: "domcontentloaded" }));
  assert.deepEqual(errors, []);
} finally { await browser.close(); }
