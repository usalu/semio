/** 🧪️ Checks for persistence, project files, history names and frame times. */
export async function persistenceAndProject(h) {
  const { page, check, timings, open, pixels, digest, settle, drag, command, sourceFile, largeFile, out, join, fresh, ready } = h;
  const { readFileSync } = await import("node:fs");
  const { inflateRawSync } = await import("node:zlib");
  const { createRequire } = await import("node:module");
  const Ajv = createRequire(import.meta.url)("ajv/dist/2020.js");

  await open(sourceFile);
  const first = () => page.textContent("#history-list li:first-child button");
  check("first history entry has a name", (await first()) === "Opened image", await first());
  await page.keyboard.press("b");
  await drag([[50, 50], [300, 200]]);
  await page.click("#layer-addLayer");
  await command("select", "selectAll");
  await page.locator("#fg").fill("#3366cc");
  await command("select", "fillSelection");
  await page.locator("#field-blend").selectOption("screen");
  await settle();
  const edited = await digest();
  await page.waitForFunction(() => window.poc.saved(), null, { timeout: 20000 });
  await page.reload();
  await ready();
  await ready();
  await settle();
  check("reload restores layers and pixels from IndexedDB", (await digest()) === edited);
  const restored = await page.evaluate(() => ({ entries: window.poc.doc.entries.length, cursor: window.poc.doc.cursor }));
  check("history survives a reload", restored.entries === 5 && restored.cursor === 5 && (await first()) === "Opened image", JSON.stringify(restored));
  for (let i = 0; i < 5; i++) (await page.keyboard.press("Meta+z"), await settle());
  const source = await h.source;
  check("undo after reload restores the opened image exactly", (await pixels()).every((v, i) => v === source.data[i]));
  for (let i = 0; i < 5; i++) (await page.keyboard.press("Meta+Shift+z"), await settle());
  check("redo after reload is exact", (await digest()) === edited);

  const [download] = await Promise.all([page.waitForEvent("download"), command("file", "saveProject")]);
  const file = join(out, "saved.semio-raster");
  await download.saveAs(file);
  const bytes = readFileSync(file);
  const length = bytes.readUInt32LE(4);
  const header = JSON.parse(bytes.subarray(8, 8 + length).toString("utf8"));
  const validate = new Ajv({ strict: false }).compile(JSON.parse(readFileSync(new URL("./src/project.schema.json", import.meta.url), "utf8")));
  check("project header validates against its JSON schema (ajv)", validate(header), JSON.stringify(validate.errors ?? ""));
  let offset = 8 + length;
  const sizes = header.layers.map(l => {
    const size = l.pixels ? inflateRawSync(bytes.subarray(offset, (offset += l.pixels))).length : 0;
    offset += l.mask;
    return size;
  });
  check("project layers inflate with node zlib to full RGBA", sizes.every(s => s === 400 * 300 * 4) && offset === bytes.length, sizes.join());
  await fresh();
  await page.setInputFiles("#file", file);
  await page.waitForFunction(() => window.poc.doc.layers.length === 2, null, { timeout: 20000 });
  await settle();
  check("project reopen is pixel exact with layers and blend mode", (await digest()) === edited && (await page.evaluate(() => window.poc.doc.layers[1].blend)) === "screen");
}

export async function frameTimes(h) {
  const { page, check, timings, settle, screen, largeFile, fresh } = h;
  await fresh();
  await page.setInputFiles("#file", largeFile);
  await page.waitForFunction(() => window.poc.doc.width === 4000, null, { timeout: 60000 });
  await settle();
  const run = async (label, size) => {
    await page.keyboard.press("b");
    await page.locator("#field-size").fill(String(size));
    await page.evaluate(() => {
      window.poc.frames.length = 0;
      window.intervals = [];
      let last = performance.now();
      window.watching = true;
      const tick = now => (window.intervals.push(now - last), (last = now), window.watching && requestAnimationFrame(tick));
      requestAnimationFrame(tick);
    });
    const from = await screen(400, 400), to = await screen(3400, 2400);
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    for (let i = 1; i <= 90; i++) await page.mouse.move(from.x + ((to.x - from.x) * i) / 90, from.y + ((to.y - from.y) * i) / 90 + Math.sin(i / 6) * 60);
    await page.mouse.up();
    await settle();
    const measured = await page.evaluate(() => {
      window.watching = false;
      const sorted = list => [...list].sort((a, b) => a - b);
      const work = sorted(window.poc.frames), gaps = sorted(window.intervals.slice(2));
      const at = (list, q) => Math.round(list[Math.min(list.length - 1, Math.floor(list.length * q))] * 10) / 10;
      return { frames: work.length, workMedianMs: at(work, 0.5), workP95Ms: at(work, 0.95), workMaxMs: at(work, 1), intervalMedianMs: at(gaps, 0.5), intervalP95Ms: at(gaps, 0.95) };
    });
    timings[label] = measured;
    check(`${label}: stroke frame work stays within 16 ms (p95)`, measured.workP95Ms <= 16, JSON.stringify(measured));
  };
  await run("stroke12mpSize24", 24);
  await run("stroke12mpSize200", 200);
  await run("stroke12mpSize500", 500);
}

export async function advanced(h) {
  const { page, check, open, pixels, digest, settle, drag, command, idle, pixel, screen, sourceFile, out, join, ready, fresh } = h;
  const { createRequire } = await import("node:module");
  const sharp = createRequire(import.meta.url)("sharp");
  const undo = async () => (await page.keyboard.press("Meta+z"), await settle());

  await open(sourceFile);
  const original = await pixels();
  const same = data => data.every((v, i) => v === original[i]);
  await page.keyboard.press("f");
  await page.locator("#field-angle").fill("180");
  await page.locator("#field-angle").press("Tab");
  await page.click("#cmd-apply");
  await page.waitForFunction(() => window.poc.doc.cursor === 1);
  await settle();
  const turned = await sharp(sourceFile).rotate(180).ensureAlpha().raw().toBuffer();
  check("free transform by 180 degrees equals sharp rotate", (await pixels()).every((v, i) => v === turned[i]));
  await undo();
  check("free transform undoes exactly", same(await pixels()));
  await page.keyboard.press("f");
  await settle();
  await drag([[400, 300], [200, 150]]);
  await page.screenshot({ path: join(out, "08-transform.png") });
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => window.poc.doc.cursor === 1);
  await settle();
  const scaled = await pixels();
  check("free transform handle drag scales towards the opposite corner", pixel(scaled, 300, 250)[3] === 0 && pixel(scaled, 100, 75)[3] === 255, `outside=${pixel(scaled, 300, 250)} inside=${pixel(scaled, 100, 75)}`);
  await undo();
  await page.keyboard.press("v");

  await page.keyboard.press("m");
  await drag([[100, 100], [200, 180]]);
  await page.click("#cmd-addMask");
  await settle();
  let data = await pixels();
  check("mask from selection hides everything outside", pixel(data, 150, 140)[3] === 255 && pixel(data, 50, 50)[3] === 0);
  await page.click("#cmd-invertMask");
  await settle();
  data = await pixels();
  check("invert mask", pixel(data, 150, 140)[3] === 0 && pixel(data, 50, 50)[3] === 255);
  await page.click("#cmd-deleteMask");
  await settle();
  check("delete mask restores the layer exactly", same(await pixels()));
  await page.keyboard.press("Meta+d");
  await page.click("#cmd-addMask");
  await page.keyboard.press("b");
  await page.locator("#fg").fill("#000000");
  await drag([[50, 150], [350, 150]]);
  data = await pixels();
  const untouched = await page.evaluate(() => Array.from(window.poc.doc.layer.data.slice((150 * 400 + 200) * 4, (150 * 400 + 200) * 4 + 4)));
  check("painting black on the mask hides pixels without changing them", pixel(data, 200, 150)[3] === 0 && untouched.join() === pixel(original, 200, 150).join());
  await page.screenshot({ path: join(out, "09-mask.png") });
  await undo();
  check("mask stroke undoes exactly", same(await pixels()));
  await drag([[50, 150], [350, 150]]);
  const masked = await digest();
  await page.waitForFunction(() => window.poc.saved(), null, { timeout: 20000 });
  await page.reload();
  await ready();
  await page.waitForFunction(() => window.poc.doc.layer.mask, null, { timeout: 20000 }).catch(() => {});
  await settle();
  check("mask survives a reload", (await digest()) === masked);
  await page.click("#cmd-applyMask");
  await settle();
  check("apply mask keeps the composite", (await digest()) === masked && (await page.evaluate(() => !window.poc.doc.layer.mask)));

  await open(sourceFile);
  await page.keyboard.press("s");
  const at = await screen(50, 50);
  await page.keyboard.down("Alt");
  await page.mouse.click(at.x, at.y);
  await page.keyboard.up("Alt");
  await drag([[250, 200], [270, 200]]);
  data = await pixels();
  check("clone stamp copies the source offset", pixel(data, 260, 200).join() === pixel(original, 60, 50).join(), `${pixel(data, 260, 200)} vs ${pixel(original, 60, 50)}`);
  await undo();
  check("clone stamp undoes exactly", same(await pixels()));

  await command("filter", "curves");
  const box = await page.locator("#curve").boundingBox();
  const curve = (x, y) => [box.x + 1 + (x / 255) * (box.width - 3), box.y + 2 + ((255 - y) / 255) * (box.height - 3)];
  for (const [from, to] of [[[0, 0], [0, 255]], [[255, 255], [255, 0]]]) {
    await page.mouse.move(...curve(...from));
    await page.mouse.down();
    await page.mouse.move(...curve(from[0] === 0 ? -20 : 280, from[0] === 0 ? 290 : -30), { steps: 4 });
    await page.mouse.up();
  }
  await page.waitForTimeout(300);
  await page.screenshot({ path: join(out, "10-curves.png") });
  await page.click("#dialog-apply");
  await idle();
  await settle();
  const negated = await sharp(sourceFile).negate({ alpha: false }).ensureAlpha().raw().toBuffer();
  check("inverted curve equals sharp negate", (await pixels()).every((v, i) => v === negated[i]));
  await undo();

  const morph = async (kind, radius) => {
    await page.keyboard.press("m");
    await drag([[100, 100], [200, 180]]);
    await command("select", kind);
    await page.fill("#field-radius", String(radius));
    await page.click("#dialog-apply");
    await idle();
    await page.locator("#fg").fill("#000000");
    await command("select", "fillSelection");
    const result = await pixels();
    await undo();
    await page.keyboard.press("Meta+d");
    return result;
  };
  const black = (result, x, y) => pixel(result, x, y).slice(0, 3).join() === "0,0,0";
  const grown = await morph("grow", 10);
  check("grow selection by 10", black(grown, 90, 140) && !black(grown, 89, 140), `${pixel(grown, 90, 140)} / ${pixel(grown, 89, 140)}`);
  const shrunk = await morph("shrink", 10);
  check("shrink selection by 10", black(shrunk, 110, 140) && !black(shrunk, 109, 140), `${pixel(shrunk, 110, 140)} / ${pixel(shrunk, 109, 140)}`);
  const soft = await morph("feather", 12);
  const edge = pixel(soft, 100, 140)[0], full = pixel(original, 100, 140)[0];
  check("feather selection gives a soft edge", black(soft, 150, 140) && edge > 0 && edge < full, `edge ${edge} of ${full}`);
}

export async function layouts(h) {
  const { check, browser, url, out, join, sourceFile, problems, timings } = h;
  for (const [width, height] of [[375, 812], [768, 1024]]) {
    const context = await browser.newContext({ viewport: { width, height }, hasTouch: true, isMobile: h.engine === "chromium", locale: "en-US" });
    const page = await context.newPage();
    page.on("pageerror", e => problems.push(String(e)));
    page.on("console", m => m.type() === "error" && problems.push(m.text()));
    await page.goto(url);
    await page.waitForFunction(() => document.body.dataset.ready);
    await page.setInputFiles("#file", sourceFile);
    await page.waitForFunction(() => window.poc.doc.width === 400);
    await page.waitForTimeout(200);
    const layout = await page.evaluate(() => {
      const wide = ["header", "#options", "main", "footer", ".stage", "#tools"].filter(s => document.querySelector(s).getBoundingClientRect().right > innerWidth + 0.5);
      const stage = document.querySelector(".stage").getBoundingClientRect();
      return { wide, width: document.documentElement.scrollWidth, stageWidth: stage.width, stageHeight: stage.height };
    });
    check(`${width}px: no horizontal overflow and a usable canvas`, !layout.wide.length && layout.width <= width && layout.stageWidth >= width * 0.6 && layout.stageHeight >= height * 0.55, JSON.stringify(layout));
    if (h.engine === "chromium") {
    const session = await context.newCDPSession(page);
    const touch = (type, points) => session.send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
    const box = await page.locator("#view").boundingBox();
    const cx = box.x + box.width / 2, cy = box.y + box.height / 2;
    const digest = () => page.evaluate(() => Array.from(window.poc.composite()).reduce((s, v, i) => (s + v * ((i % 977) + 1)) % 2147483647, 0));
    const before = await digest();
    await page.tap("#tool-brush");
    await touch("touchStart", [[cx - 40, cy]]);
    for (let i = 1; i <= 8; i++) await touch("touchMove", [[cx - 40 + i * 10, cy]]);
    await touch("touchEnd", []);
    await page.waitForTimeout(100);
    const painted = await digest();
    check(`${width}px: one finger paints`, painted !== before);
    const zoom = await page.evaluate(() => window.poc.view.zoom);
    await touch("touchStart", [[cx - 30, cy], [cx + 30, cy]]);
    for (let i = 1; i <= 6; i++) await touch("touchMove", [[cx - 30 - i * 10, cy], [cx + 30 + i * 10, cy]]);
    await touch("touchEnd", []);
    await page.waitForTimeout(100);
    const after = await page.evaluate(() => window.poc.view.zoom);
    check(`${width}px: two fingers zoom without painting`, after > zoom * 2 && (await digest()) === painted, `${zoom.toFixed(2)} -> ${after.toFixed(2)}`);
    }
    if (width < 600) await page.tap("#cmd-panels");
    check(`${width}px: layers are reachable`, await page.locator("#layer-addLayer").isVisible());
    await page.screenshot({ path: join(out, `11-${width}px.png`) });
    if (width < 600) await page.tap("#cmd-panels");
    await page.tap("#menu-filter");
    await page.waitForTimeout(200);
    const menu = await page.locator("#cmd-invert").boundingBox();
    check(`${width}px: menus open inside the screen`, menu && menu.x >= 0 && menu.x + menu.width <= width && menu.y + menu.height <= height, JSON.stringify(menu));
    await context.close();
  }
}

export async function largeOperations(h) {
  const { page, check, timings, settle, drag, command, idle, largeFile, fresh } = h;
  await fresh();
  await page.setInputFiles("#file", largeFile);
  await page.waitForFunction(() => window.poc.doc.width === 4000, null, { timeout: 60000 });
  await settle();
  await page.waitForFunction(() => window.poc.saved(), null, { timeout: 60000 });
  const measure = async (name, action) => {
    const started = Date.now();
    await action();
    await idle();
    await settle();
    timings[name] = Date.now() - started;
  };
  const message = () => page.textContent("#message");
  await command("filter", "brightnessContrast");
  await page.waitForTimeout(500);
  await page.evaluate(() => (document.getElementById("message").textContent = ""));
  await page.locator("#field-brightness").fill("20");
  await page.waitForFunction(() => /Preview · \d+ ms/.test(document.getElementById("message").textContent));
  timings.livePreview12mpReportedMs = Number((await message()).match(/(\d+) ms/)[1]);
  await page.click("#dialog-cancel");
  await measure("selectAll12mpMs", () => page.keyboard.press("Meta+a"));
  await measure("fill12mpMs", () => page.keyboard.press("Alt+Delete"));
  await measure("undo12mpFillMs", () => page.keyboard.press("Meta+z"));
  await page.keyboard.press("Meta+d");
  await page.keyboard.press("o");
  await measure("ellipseSelect12mpMs", () => drag([[100, 100], [2500, 2800]]));
  await measure("feather12mpMs", async () => (await command("select", "feather"), await page.click("#dialog-apply")));
  await page.keyboard.press("Meta+d");
  await page.click("#layer-duplicate");
  await measure("mergeDown12mpMs", () => page.click("#layer-mergeDown"));
  await measure("exportPng12mpMs", () => page.evaluate(() => window.poc.exportBlob("image/png", 1).then(b => b.size)));
  await measure("encodeProject12mpMs", () => page.evaluate(() => window.poc.encode().then(b => b.size)));
  await page.evaluate(() => {
    window.gaps = [];
    let last = performance.now();
    window.watching = true;
    const tick = now => (window.gaps.push(now - last), (last = now), window.watching && requestAnimationFrame(tick));
    requestAnimationFrame(tick);
  });
  await command("image", "flipH");
  await page.waitForFunction(() => window.poc.saved(), null, { timeout: 60000 });
  timings.longestFrameDuringFlipAndAutosave12mpMs = Math.round(await page.evaluate(() => ((window.watching = false), Math.max(...window.gaps.slice(2)))));
  await page.keyboard.press("f");
  await page.locator("#field-angle").fill("15");
  await page.locator("#field-angle").press("Tab");
  await measure("freeTransform12mpMs", async () => {
    await page.click("#cmd-apply");
    await page.waitForFunction(() => window.poc.doc.entries.at(-1).label === "transform", null, { timeout: 120000 });
  });
  check("12 MP operations complete", (await page.evaluate(() => window.poc.doc.width)) === 4000);
}

export async function noisyPhoto(h) {
  const { page, check, timings, settle, idle, command, drag, out, join, fresh } = h;
  const { createRequire } = await import("node:module");
  const sharp = createRequire(import.meta.url)("sharp");
  const file = join(out, "photo-12mp.jpg");
  await sharp({ create: { width: 4000, height: 3000, channels: 3, noise: { type: "gaussian", mean: 128, sigma: 40 } } }).jpeg({ quality: 90 }).toFile(file);
  await fresh();
  const measure = async (name, action) => {
    const started = Date.now();
    await action();
    await idle();
    await settle();
    timings[name] = Date.now() - started;
  };
  await measure("photoOpenMs", async () => (await page.setInputFiles("#file", file), await page.waitForFunction(() => window.poc.doc.width === 4000, null, { timeout: 60000 })));
  await measure("photoAutosaveMs", () => page.waitForFunction(() => window.poc.saved(), null, { timeout: 60000 }));
  await measure("photoExportPngMs", () => page.evaluate(() => window.poc.exportBlob("image/png", 1).then(b => b.size)));
  await measure("photoExportJpegMs", () => page.evaluate(() => window.poc.exportBlob("image/jpeg", 0.92).then(b => b.size)));
  await measure("photoSaveProjectMs", () => page.evaluate(() => window.poc.encode().then(b => b.size)));
  await measure("photoInvertMs", () => command("filter", "invert"));
  await measure("photoUndoMs", () => page.keyboard.press("Meta+z"));
  await page.keyboard.press("w");
  await measure("photoWandMs", () => drag([[2000, 1500]]));
  check("noisy 12 MP photo opens, filters, saves and exports", (await page.evaluate(() => window.poc.doc.width)) === 4000);
}
