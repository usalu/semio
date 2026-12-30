/** 📱️ Sends trusted mixed and camera-only multitouch gestures to the packaged 3D editor. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18843";
const width = Number(process.argv[3] ?? 390);

(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({ viewport: { width, height: 900 }, locale: "en-US", isMobile: true, hasTouch: true });
    await page.goto(`${origin}/#/playground/plan?p=city-car~2`, { waitUntil: "domcontentloaded" });
    await page.getByRole("button", { name: "Use the linked composition" }).tap();
    await page.locator('[data-placement="url-0"]:visible').first().tap();
    await page.getByRole("button", { name: "Add waypoint", exact: true }).tap();
    await page.getByRole("link", { name: "3D", exact: true }).tap();
    const model = page.locator('[data-model-playground][data-state="ready"]');
    const waypoint = model.locator('[data-model-waypoint="0"]:visible').first();
    await waypoint.waitFor({ timeout: 90000 });
    await waypoint.scrollIntoViewIfNeeded();
    const canvas = model.locator("[data-model-canvas]");
    const bounds = await canvas.boundingBox();
    const marker = await waypoint.boundingBox();
    assert(bounds && marker);
    const x = marker.x + marker.width / 2;
    const y = marker.y + marker.height / 2;
    const left = bounds.x + 30;
    const right = bounds.x + bounds.width - 30;
    const lower = bounds.y + bounds.height - 44;
    const readPoint = () => Promise.all(["X", "Z"].map((axis) => page.getByLabel(`Waypoint 1 ${axis}`, { exact: true }).inputValue()));
    const persisted = await readPoint();
    const projection = () => waypoint.evaluate((button) => [button.style.left, button.style.top]);
    const startingProjection = await projection();
    const session = await page.context().newCDPSession(page);
    const touch = (type, ...points) => session.send("Input.dispatchTouchEvent", {
      type,
      touchPoints: points.map(([id, contactX, contactY]) => ({ id, x: contactX, y: contactY, radiusX: 4, radiusY: 4 })),
    });
    const movedX = x + 17;
    await touch("touchStart", [1, x, y]);
    await touch("touchMove", [1, movedX, y + 9]);
    assert.deepEqual(await readPoint(), persisted);
    const preview = await waypoint.boundingBox();
    assert(preview && Math.hypot(preview.x - marker.x, preview.y - marker.y) > 3, "Waypoint should preview a lone touch");
    await touch("touchStart", [1, movedX, y + 9], [2, right, lower]);
    await touch("touchMove", [1, movedX + 9, y + 11], [2, right - 16, lower - 10]);
    await touch("touchEnd");
    assert.deepEqual(await projection(), startingProjection, "Mixed gesture should keep the camera projection");
    const canceled = await waypoint.boundingBox();
    assert(canceled && Math.hypot(canceled.x - marker.x, canceled.y - marker.y) < 1, "Mixed gesture should restore the preview");
    assert.deepEqual(await readPoint(), persisted);

    await touch("touchStart", [3, left + 36, lower], [4, right - 36, lower]);
    for (const expansion of [8, 16, 24, 32]) {
      await touch("touchMove", [3, left + 36 - expansion, lower], [4, right - 36 + expansion, lower]);
    }
    await touch("touchEnd");
    const pinched = await waypoint.boundingBox();
    assert(pinched && Math.hypot(pinched.x - canceled.x, pinched.y - canceled.y) > 2, "Camera-only pinch should reproject the handle");
    assert.deepEqual(await readPoint(), persisted);
    console.log(JSON.stringify({ staged: true, viewport: width, touchPreview: "moved", mixedGesture: "canceled", cameraPinch: "reprojected" }));
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
