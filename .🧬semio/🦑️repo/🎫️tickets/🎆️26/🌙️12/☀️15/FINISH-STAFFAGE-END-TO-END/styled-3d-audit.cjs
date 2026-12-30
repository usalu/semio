/** 🛁️ Checks non-realistic rendered geometry and model exports against the preceding release. */
const assert = require("node:assert/strict");
const { chromium } = require(require.resolve("playwright", { paths: [process.cwd()] }));
const { validateBytes } = require("gltf-validator");

const [baseline = "http://127.0.0.1:18765", candidate = "http://127.0.0.1:18773"] = process.argv.slice(2);
const route = "/#/components/reclaimed-cast-iron-bathtub?";
const options = "st=retro&scale=50&pose=footed-key&view=dark-line";

async function check(browser, origin) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", locale: "en-US", acceptDownloads: true });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("response", (response) => {
    if (response.status() >= 400 && new URL(response.url()).origin === origin) errors.push(response.url());
  });
  page.on("requestfailed", (request) => errors.push(request.url() + " " + request.failure()?.errorText));
  try {
    await page.goto(origin + route + "vp=front&" + options);
    const svg = page.locator("[data-viewer] [data-stage] [data-staffage-figure] svg").first();
    await svg.waitFor({ timeout: 60_000 });
    await page.waitForFunction(() => {
      const viewer = document.querySelector("[data-viewer]");
      return viewer?.querySelector('[data-stage][aria-busy="true"]') === null && !/Loading the .* rendition/i.test(viewer.innerText);
    }, undefined, { timeout: 60_000 });
    const ink = await svg.evaluate((element) => element.outerHTML);
    await page.evaluate((hash) => { location.hash = hash; }, route.slice(1) + "vp=model&" + options);
    const canvas = page.locator("[data-model-figure] canvas:visible").first();
    await canvas.waitFor({ timeout: 60_000 });
    await page.waitForTimeout(3000);
    const image = await canvas.screenshot();
    const box = await canvas.boundingBox();
    assert(box && box.width > 0 && box.height > 0);
    const x = box.x + box.width / 2;
    const y = box.y + box.height / 2;
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(x + 30, y, { steps: 4 });
    await page.mouse.up();
    await page.locator("header").getByRole("button", { name: "Export", exact: true }).click();
    const card = page.locator("[data-section=export] [data-format=glb]");
    const download = page.waitForEvent("download", { timeout: 60_000 });
    await card.getByRole("button").last().click();
    const chunks = [];
    for await (const chunk of await (await download).createReadStream()) chunks.push(chunk);
    const bytes = Buffer.concat(chunks);
    const validation = await validateBytes(new Uint8Array(bytes));
    assert.equal(validation.issues.numErrors, 0);
    assert.deepEqual(errors, []);
    return { ink, image, modelBytes: bytes.length };
  } finally {
    await page.close();
  }
}

async function main() {
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const expected = await check(browser, baseline);
    const actual = await check(browser, candidate);
    assert.equal(actual.ink, expected.ink);
    assert.equal(actual.modelBytes, expected.modelBytes);
    console.log({ styledSvgEqual: true, modelBytes: actual.modelBytes, screenshotEqual: actual.image.equals(expected.image) });
  } finally {
    await browser.close();
  }
}

main().catch((error) => { console.error(error); process.exitCode = 1; });
