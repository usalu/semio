/** 🧪️ Exercises the curved playground, styles and real scene downloads in production bundles. */
const assert = require("node:assert/strict");
const { readFile } = require("node:fs/promises");
const { chromium, webkit } = require("playwright");

async function download(page, control) {
  const pending = page.waitForEvent("download", { timeout: 90000 });
  await control.click({ timeout: 90000 });
  const file = await pending;
  assert.equal(await file.failure(), null);
  return readFile(await file.path());
}

async function decodeVideo(page, bytes, format) {
  const decoder = await page.context().newPage();
  try { return await decoder.evaluate(async ({ base64, mime }) => {
    const source = URL.createObjectURL(new Blob([Uint8Array.from(atob(base64), (char) => char.charCodeAt(0))], { type: mime }));
    const video = document.createElement("video");
    video.muted = true;
    try {
      await new Promise((resolve, reject) => {
        const deadline = setTimeout(() => reject(new Error("Timed out decoding download")), 10000);
        video.onloadeddata = () => { clearTimeout(deadline); resolve(); };
        video.onerror = () => { clearTimeout(deadline); reject(new Error("Cannot decode download")); };
        video.src = source;
      });
      const canvas = document.createElement("canvas");
      canvas.width = video.videoWidth;
      canvas.height = video.videoHeight;
      const context = canvas.getContext("2d");
      function frame() {
        context.drawImage(video, 0, 0);
        const raster = context.getImageData(0, 0, canvas.width, canvas.height).data;
        return raster.reduce((hash, value, index) => index % 17 === 0 ? (Math.imul(hash, 31) + value) | 0 : hash, 0);
      }
      const first = frame();
      await video.play();
      const limit = performance.now() + 10000;
      while (video.currentTime < 0.65 && !video.ended && performance.now() < limit) {
        await new Promise(resolve => setTimeout(resolve, 50));
      }
      video.pause();
      if (video.currentTime <= 0.1) throw new Error("The video did not advance");
      return { width: canvas.width, height: canvas.height, changed: first !== frame() };
    } finally { URL.revokeObjectURL(source); }
  }, { base64: bytes.toString("base64"), mime: `video/${format}` }); } finally { await decoder.close(); }
}

async function setNumber(container, name, value) {
  const field = container.getByLabel(name, { exact: true });
  await field.fill(String(value));
  await field.press("Tab");
}

async function check(browser, base) {
  const touch = process.env.STAFFAGE_VERIFY_TOUCH === "true";
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: touch, locale: "en-US", acceptDownloads: true });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (error) => { errors.push(error.message); console.error(error.message); });
  await page.goto(base + "#/playground/plan", { waitUntil: "domcontentloaded" });
  await page.getByRole("searchbox", { name: "Search assets" }).fill("Walking Commuter");
  await page.getByRole("button", { name: /^Walking Commuter/ }).first().click();
  const waypoint = page.getByRole("button", { name: "Add waypoint", exact: true });
  await waypoint.click();
  await waypoint.click();
  const lateral = page.getByLabel("Waypoint 2 Z", { exact: true });
  await lateral.fill("2");
  await lateral.press("Tab");
  await page.getByRole("button", { name: "Add clip phase", exact: true }).click();
  const clip = page.getByLabel("Animation clip 1", { exact: true });
  const choices = await clip.locator("option").allTextContents();
  assert(choices.length >= 2);
  await clip.selectOption({ index: 1 });
  await page.waitForFunction((changedClip) => {
    const projection = localStorage.getItem("semio.staffage.v1");
    return projection && JSON.parse(projection).state.playground.placements[0]?.phases?.[0]?.clip === changedClip;
  }, await clip.inputValue());
  const saved = await page.evaluate(() => JSON.parse(localStorage.getItem("semio.staffage.v1")).state.playground.placements[0]);
  assert.equal(saved.autoTiming, true);
  assert(saved.speedMS > 0);
  assert.equal(saved.path.length, 2);
  assert.equal(saved.path[1].zM, 2);
  assert.equal(saved.phases.length, 1);
  assert.notEqual(saved.phases[0].clip, saved.pick.clip);
  const outline = page.locator('[data-stage="plan"] svg polyline').first();
  assert((await outline.getAttribute("points")).split(/\s+/).length > 16);
  await page.locator('summary').filter({ hasText: /^Scene settings$/ }).click();
  await page.getByRole("radio", { name: "Goofy" }).click();
  await page.locator('[data-stage="plan"] [data-placed-style="goofy"]').waitFor({ timeout: 45000 });
  const svg = await download(page, page.getByRole("button", { name: "Quick export SVG", exact: true }));
  assert(await page.evaluate(text => new DOMParser().parseFromString(text, "image/svg+xml").querySelector("parsererror") === null, svg.toString()));
  const stage = page.locator('[data-stage="plan"]');
  const actor = stage.locator('button[data-placement]').first();
  await actor.click({ button: "right" });
  const menu = page.getByRole("menu", { name: "Placement actions" });
  await menu.getByRole("menuitem", { name: "Duplicate" }).waitFor();
  const menuBox = await menu.boundingBox();
  assert(menuBox.x >= 0 && menuBox.y >= 0 && menuBox.x + menuBox.width <= 390 && menuBox.y + menuBox.height <= 844);
  await page.keyboard.press("End");
  assert(await menu.getByRole("menuitem", { name: "Remove" }).evaluate(element => element === document.activeElement));
  await page.keyboard.press("Escape");
  assert(await actor.evaluate(element => element === document.activeElement));
  if (touch) {
    await stage.getByRole("button", { name: "Placement actions", exact: true }).tap();
    await menu.waitFor();
    await page.keyboard.press("Escape");
    await stage.getByRole("button", { name: "Waypoint 2", exact: true }).tap();
    await stage.getByRole("button", { name: "Waypoint 2 actions", exact: true }).tap();
    const waypointActions = page.getByRole("menu", { name: "Waypoint actions", exact: true });
    await waypointActions.getByRole("menuitem", { name: "Remove waypoint" }).waitFor();
    await page.keyboard.press("Escape");
  }
  await page.locator('summary').filter({ hasText: /^Export with options$/ }).click();
  const exportOptions = page.locator('details').filter({ has: page.locator('summary').filter({ hasText: /^Export with options$/ }) });
  await exportOptions.getByLabel("Format", { exact: true }).selectOption("pdf");
  const pdf = await download(page, exportOptions.getByRole("button", { name: "Export", exact: true }));
  assert.match(pdf.subarray(0, 8).toString(), /^%PDF-/);
  await exportOptions.getByLabel("Format", { exact: true }).selectOption("dxf");
  const dxf = await download(page, exportOptions.getByRole("button", { name: "Export", exact: true }));
  assert.match(dxf.toString(), /LWPOLYLINE/);
  await exportOptions.getByLabel("Format", { exact: true }).selectOption("dwg");
  const dwg = await download(page, exportOptions.getByRole("button", { name: "Export", exact: true }));
  assert.equal(dwg.subarray(0, 6).toString(), "AC1024");
  const video = {};
  if (process.env.STAFFAGE_VERIFY_RANGES === "true") {
    const format = exportOptions.getByLabel("Format", { exact: true });
    const output = exportOptions.getByRole("button", { name: "Export", exact: true });
    for (const codec of ["webm", "mp4", "png-sequence"]) {
      await format.selectOption(codec);
      const fromPlayhead = exportOptions.getByRole("checkbox", { name: "From playhead" });
      if (await fromPlayhead.isChecked()) await fromPlayhead.uncheck();
      await setNumber(exportOptions, "Start", 0);
      await setNumber(exportOptions, "End", 1.2);
      await setNumber(exportOptions, "Frame rate", 8);
      await setNumber(exportOptions, "Resolution", 72);
      if (await output.isDisabled()) { video[codec] = "unavailable"; continue; }
      const bytes = await download(page, output);
      console.log(JSON.stringify({ codec, downloadedBytes: bytes.length }));
      if (codec === "png-sequence") {
        assert.equal(bytes.subarray(0, 2).toString(), "PK");
        assert.match(bytes.toString("latin1"), /\.png/);
        video[codec] = { bytes: bytes.length };
      } else {
        const decoded = await decodeVideo(page, bytes, codec);
        assert(decoded.changed, `${codec} export contains repeated frames`);
        assert(decoded.width > 0 && decoded.height > 0);
        video[codec] = { bytes: bytes.length, ...decoded };
      }
    }
    assert.notEqual(video["png-sequence"], "unavailable");
  }
  await page.locator('[data-tab="model"]').filter({ visible: true }).first().click();
  const glb = await download(page, page.getByRole("button", { name: "Quick export GLB", exact: true }));
  assert.equal(glb.subarray(0, 4).toString(), "glTF");
  const glbScene = JSON.parse(glb.subarray(20, 20 + glb.readUInt32LE(12)).toString().trim());
  assert((glbScene.animations?.length ?? 0) > 0);
  const model = page.locator('[data-stage="model"]');
  const modelSelection = model.locator("[data-selection-marker]");
  await modelSelection.waitFor();
  const modelCanvas = model.locator("[data-model-canvas]");
  if (process.env.STAFFAGE_VERIFY_HOVER === "true") {
    await modelCanvas.scrollIntoViewIfNeeded();
    const markerBox = await modelSelection.boundingBox();
    const frameBox = await modelCanvas.boundingBox();
    const hoverMarker = model.locator("[data-hover-marker]");
    let picked = false;
    for (const above of [16, 8, 24, 32, 48, 64]) {
      for (const sideways of [0, -6, 6, -12, 12]) {
        const x = markerBox.x + markerBox.width / 2 + sideways;
        const y = markerBox.y + markerBox.height / 2 - above;
        if (x < frameBox.x || x > frameBox.x + frameBox.width || y < frameBox.y || y > frameBox.y + frameBox.height) continue;
        await page.mouse.move(x, y);
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
        if (await hoverMarker.isVisible()) { picked = true; break; }
      }
      if (picked) break;
    }
    assert(picked, "3D ray picking must show the hover indicator");
    await page.mouse.move(0, 0);
    await hoverMarker.waitFor({ state: "hidden" });
  }
  await modelCanvas.focus();
  await page.keyboard.press("Shift+F10");
  await menu.waitFor();
  await page.keyboard.press("Escape");
  assert(await modelCanvas.evaluate(element => element === document.activeElement));
  if (touch) {
    await model.getByRole("button", { name: "Placement actions", exact: true }).tap();
    await menu.getByRole("menuitem", { name: "Duplicate" }).waitFor();
    await page.keyboard.press("Escape");
  }
  const motion = model.getByLabel("Motion", { exact: true });
  await motion.selectOption("still");
  const still = await download(page, model.getByRole("button", { name: "Export", exact: true }));
  const stillScene = JSON.parse(still.subarray(20, 20 + still.readUInt32LE(12)).toString().trim());
  assert.equal(stillScene.animations?.length ?? 0, 0);
  if (process.env.STAFFAGE_VERIFY_RANGES === "true") {
    await motion.selectOption("animation");
    await model.getByLabel("Representation", { exact: true }).selectOption("light-solid");
    await setNumber(model, "Start", 0.25);
    await setNumber(model, "End", 1.75);
    await setNumber(model, "Sampling rate", 4);
    const ranged = await download(page, model.getByRole("button", { name: "Export", exact: true }));
    const rangeScene = JSON.parse(ranged.subarray(20, 20 + ranged.readUInt32LE(12)).toString().trim());
    const inputs = rangeScene.animations.flatMap((animation) => animation.samplers.map((sampler) => rangeScene.accessors[sampler.input]));
    const duration = Math.max(...inputs.map((input) => input.max[0]));
    assert(Math.abs(duration - 1.5) < 0.0001, `ranged GLB duration: ${duration}`);
  }
  await model.getByLabel("Format", { exact: true }).selectOption("fbx");
  if (process.env.STAFFAGE_VERIFY_FBX_STILL === "true") await motion.selectOption("animation");
  const fbx = await download(page, model.getByRole("button", { name: "Export", exact: true }));
  assert(fbx.length > 1000);
  assert.match(fbx.subarray(0, 100).toString(), /FBX/);
  if (process.env.STAFFAGE_VERIFY_FBX_STILL === "true") {
    await motion.selectOption("still");
    const fbxStill = await download(page, model.getByRole("button", { name: "Export", exact: true }));
    assert.match(fbxStill.subarray(0, 100).toString(), /FBX/);
    assert.notDeepEqual(fbxStill, fbx);
    const { FBXLoader } = await import("three/addons/loaders/FBXLoader.js");
    const load = (bytes) => new FBXLoader().parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "");
    assert(load(fbx).animations.length > 0);
    assert.equal(load(fbxStill).animations.length, 0);
  }
  console.log(JSON.stringify({ speedMS: saved.speedMS, phase: saved.phases[0], svgBytes: svg.length, pdfBytes: pdf.length, dxfBytes: dxf.length, dwgBytes: dwg.length, glbBytes: glb.length, fbxBytes: fbx.length, touch, video, errors }));
  assert.deepEqual(errors, []);
}

(async () => {
  const engine = process.argv[3] === "webkit" ? webkit : chromium;
  assert(process.argv[2], "Usage: node scene-probe.cjs URL [webkit]");
  const browser = await engine.launch({ headless: true, ...(engine === chromium && { channel: "chrome" }) });
  try { await check(browser, process.argv[2]); }
  finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
