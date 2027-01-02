import contract from "./🧪️acceptance.json" with { type: "json" };
import largeBoardFixture from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/large-board-graph.json" with { type: "json" };
import { largeBoardGraphMl } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/large-board-graph.ts";
import { selectionLatency } from "./board-interaction.mjs";

const bootDeadline = 120_000;
const profiles = [
  { name: "desktop", locale: "en-US", viewport: { width: 1440, height: 900 }, mobile: false, ready: "Apply to graph", preview: "Finished after 1 step." },
  { name: "mobile", locale: "de-DE", viewport: { width: 390, height: 844 }, mobile: true, ready: "Regelknoten hinzufügen", preview: "Nach 1 Schritt beendet.", tab: "Nachher" },
];
const elapsed = start => Math.round(performance.now() - start);
const overflow = ({ scrollWidth, clientWidth }) => Math.max(0, scrollWidth - clientWidth);
const contextOptions = (profile, locale = profile.locale) => ({
  locale, viewport: profile.viewport, ...(profile.mobile ? { isMobile: true, hasTouch: true } : {}),
});

async function measureStartup(browser, profile, url, errors) {
  const context = await browser.newContext(contextOptions(profile));
  try {
    const page = await context.newPage();
    page.on("pageerror", error => errors.push(error.message));
    const samples = [];
    for (const phase of ["cold", "warm"]) {
      const start = performance.now();
      const options = { waitUntil: "domcontentloaded", timeout: bootDeadline };
      if (phase === "cold") await page.goto(url.href, options);
      else await page.reload(options);
      const control = page.getByRole("button", { name: profile.ready, exact: true }).first();
      await control.waitFor({ state: "visible", timeout: bootDeadline });
      const readyMs = elapsed(start);
      const controlBox = await control.boundingBox();
      if (profile.tab) await page.getByRole("tab", { name: profile.tab, exact: true }).click();
      await page.getByText(profile.preview, { exact: true }).waitFor({ state: "visible", timeout: bootDeadline });
      const previewMs = elapsed(start);
      const metrics = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        clientWidth: document.documentElement.clientWidth,
        innerWidth, innerHeight,
        transferBytes: performance.getEntriesByType("resource").reduce((n, entry) => n + entry.transferSize, 0)
          + (performance.getEntriesByType("navigation")[0]?.transferSize ?? 0),
      }));
      samples.push({ phase, readyMs, previewMs, ...metrics, overflowPx: overflow(metrics), controlBox });
    }
    return samples;
  } finally { await context.close(); }
}

async function measureBoard(browser, profile, url, errors) {
  const context = await browser.newContext(contextOptions(profile, "en-US"));
  try {
    const page = await context.newPage();
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: bootDeadline });
    const file = page.getByRole("menuitem", { name: "File", exact: true });
    await file.click({ timeout: bootDeadline });
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser"),
      page.getByRole("menuitem", { name: "Import Graph…", exact: true }).click(),
    ]);
    await chooser.setFiles({
      name: "board-interaction.graphml", mimeType: "application/graphml+xml", buffer: Buffer.from(largeBoardGraphMl()),
    });
    const board = page.locator('.semio-board-2d-host[data-surface-id="trinity.rewriting.before"]');
    const before = page.getByRole("tab", { name: "Before", exact: true });
    await before.or(board).filter({ visible: true }).first().waitFor({ state: "visible", timeout: bootDeadline });
    if (!(await board.isVisible())) await before.click();
    await board.and(page.locator(`[data-board-snapshot-parsed="true"][data-board-nodes="${largeBoardFixture.firstPage.nodes}"]`))
      .waitFor({ state: "visible", timeout: bootDeadline });
    await board.scrollIntoViewIfNeeded();
    const pointerType = profile.mobile ? "touch" : "mouse";
    const selectionMs = [];
    for (let index = 0; index < contract.boardInteraction.samples; index++) {
      selectionMs.push(await selectionLatency(page, board, pointerType));
    }
    return { pointerType, visibleNodes: Number(await board.getAttribute("data-board-nodes")), selectionMs };
  } finally { await context.close(); }
}

if (process.argv.includes("--self-test")) {
  if (profiles.length !== 2 || overflow({ scrollWidth: 390, clientWidth: 390 }) !== 0 ||
      overflow({ scrollWidth: 400, clientWidth: 390 }) !== 10 || largeBoardFixture.firstPage.nodes < contract.boardInteraction.minimumNodes) {
    throw Error("Measurement fixture invalid");
  }
  console.log("measurement input self-test passed");
} else {
  const raw = process.env.REWRITING_RELEASE_URL;
  if (!raw) throw Error("REWRITING_RELEASE_URL required");
  const url = new URL(raw);
  if (!["http:", "https:"].includes(url.protocol) || url.username || url.password) throw Error("HTTP(S) candidate URL without credentials required");
  const { chromium, webkit } = await import("playwright");
  const engine = process.env.PLAYWRIGHT_RELEASE_ENGINE === "webkit" ? "webkit" : "chromium";
  const channel = process.env.PLAYWRIGHT_BROWSER_CHANNEL;
  const browser = await (engine === "webkit" ? webkit.launch() : chromium.launch(channel ? { channel } : {}));
  try {
    for (const profile of profiles) {
      const pageErrors = [];
      const samples = await measureStartup(browser, profile, url, pageErrors);
      const boardInteraction = await measureBoard(browser, profile, url, pageErrors);
      console.log(JSON.stringify({
        candidate: url.href, engine, browser: browser.version(), locale: profile.locale, profile: profile.name,
        viewport: profile.viewport, samples, boardInteraction, pageErrors,
      }));
    }
  } finally { await browser.close(); }
}
