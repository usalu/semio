/** 🚦️ Times the first usable Remodel frame and records its completed same-origin requests. */
import { createRequire } from "node:module";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [origin, destination] = process.argv.slice(2);
const out = resolve(destination);
await mkdir(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, expect } = createRequire(join(root, "package.json"))("@playwright/test");
const browser = await chromium.launch({ channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "en-US" });
const page = await context.newPage();
const report = { origin, observations: [] };
let requests = [];
context.on("requestfinished", request => {
  const url = new URL(request.url());
  if (url.origin === new URL(origin).origin) requests.push({ path: decodeURIComponent(url.pathname), sizes: request.sizes().catch(() => null) });
});

try {
  for (const phase of ["cold", "warm"]) {
    requests = [];
    const start = performance.now();
    if (phase === "cold") await page.goto(origin, { waitUntil: "commit", timeout: 120_000 });
    else await page.reload({ waitUntil: "commit", timeout: 120_000 });
    await expect(page.locator('[id="ui.menuBar.file"]')).toBeVisible({ timeout: 120_000 });
    const sample = page.locator("[data-semio-sample-offer]").getByRole("button", { name: "Close", exact: true });
    if (await sample.isVisible()) await sample.click();
    await page.locator('[id="ui.menuBar.file"]').first().click();
    await expect(page.locator('[id$="#editor.importArtifactDocument"]').first()).toBeVisible();
    const elapsedMs = Math.round(performance.now() - start);
    const received = await Promise.all(requests.map(async request => ({ path: request.path, bytes: (await request.sizes)?.responseBodySize ?? null })));
    report.observations.push({
      phase, elapsedMs, completedResources: received.length,
      responseBodyBytes: received.reduce((total, request) => total + (request.bytes ?? 0), 0),
      largest: received.toSorted((a, b) => b.bytes - a.bytes).slice(0, 12),
    });
  }
} catch (error) {
  report.failure = error.message;
  throw error;
} finally {
  await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2) + "\n");
  await browser.close();
}
