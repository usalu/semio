/** ⚡️ Verifies alternate quick exports in a touch viewport with independent format readers. */
const assert = require("node:assert/strict");
const { buffer } = require("node:stream/consumers");
const { chromium, webkit } = require("playwright");

async function quick(page, format) {
  await page.getByRole("button", { name: "Quick export formats", exact: true }).tap();
  const menu = page.getByRole("menu", { name: "Quick export formats" });
  const download = page.waitForEvent("download", { timeout: 30000 }).catch(async error => {
    console.error(JSON.stringify({ format, visibleMenu: await menu.isVisible(), feedback: (await page.locator("body").innerText()).slice(0, 1700) }));
    throw error;
  });
  await menu.getByRole("menuitem", { name: format, exact: true }).tap();
  const file = await download;
  assert.equal(await file.failure(), null);
  return { filename: file.suggestedFilename(), bytes: await buffer(await file.createReadStream()) };
}

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", acceptDownloads: true, hasTouch: true });
    const errors = [];
    const dwgRequests = [];
    page.on("pageerror", error => errors.push(error.message));
    page.on("request", request => { if (/staffage_dwg[^/]*\.wasm$/.test(new URL(request.url()).pathname)) dwgRequests.push(request.url()); });
    await page.goto(new URL("#/playground/plan", origin).href);
    await page.getByRole("searchbox", { name: "Search assets" }).fill("Walking Commuter");
    await page.getByRole("button", { name: /^Walking Commuter/ }).first().tap();
    const trigger = page.getByRole("button", { name: "Quick export formats", exact: true });
    await trigger.click({ trial: true });
    await trigger.focus();
    await page.keyboard.press("ArrowDown");
    const menu = page.getByRole("menu", { name: "Quick export formats" });
    const active = await menu.evaluate(element => element.contains(document.activeElement));
    assert(active);
    await page.keyboard.press("Escape");
    assert(await trigger.evaluate(element => element === document.activeElement));
    await page.getByText("Export with options", { exact: true }).tap();
    await page.getByLabel("Format", { exact: true }).selectOption("dxf");
    const pdf = await quick(page, "PDF");
    assert.equal(dwgRequests.length, 0, "Opening the menu and exporting a PDF must not load the DWG encoder");
    const dwg = await quick(page, "DWG");
    if (process.env.STAFFAGE_REQUIRE_DWG_REQUEST === "true") assert.equal(dwgRequests.length, 1);
    assert.match(pdf.filename, /.pdf$/);
    assert.match(dwg.filename, /.dwg$/);
    assert.equal(dwg.bytes.subarray(0, 6).toString(), "AC1024");
    const { getDocument } = await import("pdfjs-dist/legacy/build/pdf.mjs");
    const document = await getDocument({ data: new Uint8Array(pdf.bytes), useSystemFonts: true }).promise;
    assert.equal(document.numPages, 1);
    await document.destroy();
    assert.equal(await page.getByLabel("Format", { exact: true }).inputValue(), "dxf");

    await page.locator('[data-tab="model"]').filter({ visible: true }).first().tap();
    const stage = page.locator('[data-stage="model"]');
    await stage.getByLabel("Format", { exact: true }).selectOption("fbx");
    const motion = stage.getByLabel("Motion", { exact: true });
    await motion.selectOption("still");
    const fbx = await quick(page, "FBX");
    const json = await quick(page, "JSON");
    const { FBXLoader } = await import("three/addons/loaders/FBXLoader.js");
    const bytes = fbx.bytes.buffer.slice(fbx.bytes.byteOffset, fbx.bytes.byteOffset + fbx.bytes.byteLength);
    assert(new FBXLoader().parse(bytes, "").animations.length > 0);
    const documentModel = JSON.parse(json.bytes.toString());
    assert(documentModel.animations.some(animation => animation.tracks.length > 0));
    assert.equal(await motion.inputValue(), "still");
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine, dwgRequests: dwgRequests.length, results: [pdf, dwg, fbx, json].map(({ filename, bytes }) => ({ filename, size: bytes.length })) }));
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
