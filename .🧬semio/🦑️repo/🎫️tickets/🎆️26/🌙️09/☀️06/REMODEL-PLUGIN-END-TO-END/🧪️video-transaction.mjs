/** 🎞️ Verifies reconstruction controls during actual streamed video commit and abort. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [origin, destination] = process.argv.slice(2);
const out = resolve(destination);
await mkdir(out, { recursive: true });
const media = join(ticket, "🗑️generated/34-video-balanced/synthetic-capture.m4v");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, expect } = createRequire(join(root, "package.json"))("@playwright/test");
const browser = await chromium.launch({ channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const report = { steps: [], errors: [] };
let page;

/** 🎬️ Opens a fresh document and waits for visible provisional frames. */
async function begin(windowName, locale = "en-US") {
  page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale });
  page.on("pageerror", error => report.errors.push(error.message));
  page.on("console", event => { if (event.type() === "error") report.errors.push(event.text()); });
  await page.goto(origin);
  await page.locator("[data-semio-sample-offer]").getByRole("button", { name: /^(Close|Schließen)$/ }).click({ timeout: 60_000 });
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser"),
    page.locator(`[id$="remodeling-${windowName}.import-video"]`).first().click(),
  ]);
  const started = performance.now();
  await chooser.setFiles(media);
  const notice = page.getByText(/^(Importing pictures|Bilder werden importiert)/);
  const cards = page.getByRole("region", { name: /^(All photos|Alle Fotos)$/ }).getByRole("list").getByRole("button");
  const create = page.getByRole("button", { name: /^(Create model|Modell erstellen)$/ });
  await expect(cards.first()).toBeVisible({ timeout: 120_000 });
  await expect(notice).toBeVisible();
  await expect(create).toHaveCount(0, { timeout: 5_000 });
  return { cards, create, notice, started };
}

try {
  const committed = await begin("model");
  report.steps.push("Provisional photos were visible while reconstruction controls waited");
  await expect(committed.notice).toHaveCount(0, { timeout: 120_000 });
  await expect(page.locator('[data-semio-browser-documents="saved"]')).toBeVisible({ timeout: 120_000 });
  await expect(committed.create).toBeEnabled({ timeout: 15_000 });
  await expect.poll(() => committed.cards.count()).toBeGreaterThanOrEqual(12);
  report.importSeconds = Number(((performance.now() - committed.started) / 1000).toFixed(2));
  report.steps.push("Create Model enabled after the video transaction committed");
  await page.close();

  const aborted = await begin("frames", "de-DE");
  const cancelStarted = performance.now();
  await page.getByRole("button", { name: "Import abbrechen", exact: true }).click();
  await expect(aborted.notice).toHaveCount(0, { timeout: 120_000 });
  await expect(aborted.cards).toHaveCount(0, { timeout: 30_000 });
  await expect(page.locator('[id$="remodeling-frames.import-video"]').first()).toBeEnabled();
  report.cancelSeconds = Number(((performance.now() - cancelStarted) / 1000).toFixed(2));
  report.steps.push("Cancelled a Frames import from the German Model window and removed its provisional photos");
  assert.deepEqual(report.errors, []);
} catch (error) {
  report.failure = error.message;
  await page?.screenshot({ path: join(out, "failure.png") }).catch(() => {});
  throw error;
} finally {
  await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2) + "\n");
  await browser.close();
}
