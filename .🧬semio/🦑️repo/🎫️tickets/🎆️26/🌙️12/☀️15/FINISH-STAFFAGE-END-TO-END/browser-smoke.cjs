const assert = require("node:assert/strict");
const { chromium } = require(require.resolve("playwright", { paths: [process.cwd()] }));

const base = new URL(process.argv[2] ?? "http://127.0.0.1:18765").origin;
const baseline = process.argv.includes("--baseline");
const asset = "/#/humans/barista";
const exportPanel = "[data-section=export]";

async function download(page, selector) {
  const pending = page.waitForEvent("download");
  await page.locator(selector).getByRole("button").last().click();
  const file = await pending;
  const chunks = [];
  for await (const chunk of await file.createReadStream()) chunks.push(chunk);
  return Buffer.concat(chunks);
}

async function check(browser, viewport) {
  const page = await browser.newPage({ viewport, locale: "en-US", acceptDownloads: true, reducedMotion: "reduce" });
  page.setDefaultTimeout(20_000);
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("response", (response) => {
    if (response.status() >= 400 && new URL(response.url()).origin === base) errors.push(`${response.status()} ${response.url()}`);
  });
  const show = (route) => page.goto(base + route, { waitUntil: "domcontentloaded" });
  const heading = (name) => page.getByRole("heading", { name, exact: true }).waitFor();
  const setHash = (hash) => page.evaluate((value) => { window.location.hash = value; }, hash);
  const exportToggle = () => page.locator("header").getByRole("button", { name: "Export", exact: true }).click();
  try {
    await show("/#/");
    await page.getByRole("heading", { name: /Architectural Staffage Archive|Architectural staffage, drawn to scale/i }).first().waitFor();
    await show("/#/humans");
    await heading("Humans");
    await show(asset);
    await heading("Barista");
    await page.locator("[data-viewer] [data-stage]:not([data-model]) svg:visible").first().waitFor();
    await setHash("/humans/barista?vp=model");
    const canvas = page.locator("[data-model-figure] canvas:visible").first();
    await canvas.waitFor();
    const box = await canvas.boundingBox();
    assert(box && box.width > 0 && box.height > 0);
    if (viewport.width > 600) {
      await page.mouse.move(box.x + box.width / 2, box.y + Math.min(box.height / 2, 100));
      await page.mouse.down();
      await page.mouse.move(box.x + box.width / 2 + 25, box.y + Math.min(box.height / 2, 100), { steps: 4 });
      await page.mouse.up();
    }
    await setHash("/humans/barista");
    await page.locator("[data-viewer] [data-stage]:not([data-model]) svg:visible").first().waitFor();
    await exportToggle();
    await page.locator(exportPanel).waitFor();
    assert((await download(page, `${exportPanel} [data-format=svg]`)).includes("<svg"));
    if (!baseline && viewport.width > 600) {
      const dwg = await download(page, `${exportPanel} [data-format=dwg]`);
      assert.equal(dwg.subarray(0, 6).toString(), "AC1024");
      const glb = await download(page, `${exportPanel} [data-format=glb]`);
      const { validateBytes } = require("gltf-validator");
      assert.equal((await validateBytes(new Uint8Array(glb))).issues.numErrors, 0);
      const sheet = page.locator(`${exportPanel} [data-format=pdf] select`);
      assert.equal(await sheet.inputValue(), "single");
      await setHash("/humans/barista?xs=all");
      await page.waitForFunction(() => document.querySelector("[data-format=pdf] select")?.value === "all-views");
      const bytes = await download(page, `${exportPanel} [data-format=pdf]`);
      const pdfjs = await import("pdfjs-dist/legacy/build/pdf.mjs");
      const pdf = await pdfjs.getDocument({ data: new Uint8Array(bytes) }).promise;
      assert.equal(pdf.numPages, 7);
      await pdf.destroy();
      await setHash("/humans/barista?pose=pouring-latte-art&view=thermal&fl=s&xd=0.2&xf=12");
      const sequence = page.locator(`${exportPanel} [data-format=png-sequence]`);
      await sequence.and(page.locator("[data-state=available]")).waitFor();
      assert.equal(await sequence.getByRole("button").isEnabled(), true);
      const { unzipSync } = require("fflate");
      const frames = unzipSync(await download(page, `${exportPanel} [data-format=png-sequence]`));
      assert.equal(Object.keys(frames).filter((name) => name.endsWith(".png")).length, 2);
    }
    await show("/#/compare");
    await heading("Compare");
    await show("/#/playground");
    await heading("Playground");
    await page.keyboard.press("Tab");
    assert(await page.evaluate(() => document.activeElement !== document.body));
    if (!baseline && viewport.width > 600) {
      let active = 0;
      let peak = 0;
      let release;
      const holdAxonometrics = new Promise((resolve) => { release = resolve; });
      const delay = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds));
      await page.route("**/staffage-stills/houses/**", async (route) => {
        active++;
        peak = Math.max(peak, active);
        try {
          if (route.request().url().includes("/elevation-")) await delay(150);
          else await holdAxonometrics;
          await route.continue();
        } finally {
          active--;
        }
      });
      try {
        await show("/#/houses");
        await page.locator('[data-still="elevation"]').first().waitFor();
        await page.getByRole("button", { name: "Cancel", exact: true }).click();
        await page.getByRole("button", { name: "Try again", exact: true }).click();
      } finally {
        release();
      }
      await page.locator('[data-still="axonometric"]').nth(7).waitFor();
      assert(peak >= 2 && peak <= 4, `Peak concurrent still requests: ${peak}`);
      console.log(`House previews resumed with ${peak} parallel requests`);
    }
    assert.deepEqual(errors, []);
    console.log(`Passed ${viewport.width}×${viewport.height} ${baseline ? "baseline" : "current"} browser checks`);
  } finally {
    await page.close();
  }
}

async function main() {
  const executablePath = process.env.CHROME_PATH;
  const browser = await chromium.launch({ headless: true, ...(executablePath ? { executablePath } : { channel: "chrome" }) });
  try {
    for (const viewport of [{ width: 1280, height: 800 }, { width: 390, height: 844 }, { width: 820, height: 1180 }]) await check(browser, viewport);
    const german = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "de-CH", reducedMotion: "reduce" });
    await german.goto(base + "/#/humans");
    await german.getByRole("heading", { name: "Menschen", exact: true }).waitFor();
    assert.equal(await german.locator("html").getAttribute("lang"), "de");
    await german.close();
    console.log("Passed German language selection");
  } finally {
    await browser.close();
  }
}

main().catch((error) => { console.error(error); process.exitCode = 1; });
