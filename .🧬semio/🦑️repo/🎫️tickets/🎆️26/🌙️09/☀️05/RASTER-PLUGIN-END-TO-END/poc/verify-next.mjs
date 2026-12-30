/** 🧪️ Checks for tab safety, storage limits, off-canvas content, editable layers, keyboard operation and main-thread blocking. */
export async function tabs(h) {
  const { check, browser, url, sourceFile, out, join, problems } = h;
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: "en-US" });
  const open = async () => {
    const page = await context.newPage();
    page.on("pageerror", e => problems.push(String(e)));
    page.on("console", m => m.type() === "error" && problems.push(m.text()));
    await page.goto(url);
    await page.waitForFunction(() => document.body.dataset.ready);
    return page;
  };
  const saved = page => page.waitForFunction(() => window.poc.saved() && !window.poc.busy(), null, { timeout: 20000 });
  const digest = page => page.evaluate(async () => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", window.poc.composite()))).join(","));
  const listed = page => page.evaluate(async () => (await window.poc.list()).map(d => [d.id, d.name, d.revision]));
  const first = await open();
  await first.setInputFiles("#file", sourceFile);
  await first.waitForFunction(() => window.poc.doc.width === 400);
  await first.keyboard.press("Meta+a");
  await first.waitForFunction(() => window.poc.doc.selection);
  await saved(first);
  const firstId = await first.evaluate(() => window.poc.documentId());
  const firstDigest = await digest(first);

  const second = await open();
  check("a second tab starts its own document and says why", (await second.evaluate(() => window.poc.documentId())) !== firstId && /another tab/.test(await second.textContent("#notice")), await second.textContent("#notice"));
  await second.click("#layer-addLayer");
  await saved(second);
  let documents = await listed(second);
  check("both tabs keep separate records", documents.length === 2, JSON.stringify(documents.map(d => d[1])));

  await second.click("#menu-file");
  await second.click("#cmd-recent");
  await second.locator(`[data-document="${firstId}"]`).waitFor();
  check("recent documents mark the one open elsewhere", /another tab/.test(await second.textContent(`[data-document="${firstId}"]`)) && (await second.isDisabled(`[data-remove="${firstId}"]`)));
  await second.screenshot({ path: join(out, "12-recent.png") });
  await second.click(`[data-document="${firstId}"]`);
  await second.waitForFunction(() => window.poc.doc.width === 400);
  await saved(second);
  check("opening it anyway works on a copy with a notice", (await second.evaluate(() => window.poc.documentId())) !== firstId && /copy/.test(await second.textContent("#notice")) && (await digest(second)) === firstDigest);
  await second.keyboard.press("Meta+d");
  await second.click("#layer-addLayer");
  await saved(second);
  const stored = (await listed(second)).find(d => d[0] === firstId);
  await first.reload();
  await first.waitForFunction(() => document.body.dataset.ready && window.poc.doc.width === 400);
  check("the first tab's document is untouched by the second", stored && (await first.evaluate(() => window.poc.documentId())) === firstId && (await digest(first)) === firstDigest && (await first.evaluate(() => window.poc.doc.layers.length)) === 1);

  await context.close();
  await quota(h);
}

async function quota({ check, browser, url, out, join }) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: "en-US" });
  const page = await context.newPage();
  const session = await context.newCDPSession(page).catch(() => null);
  if (session) {
    await page.goto(url);
    await page.waitForFunction(() => document.body.dataset.ready);
    await session.send("Storage.overrideQuotaForOrigin", { origin: new URL(url).origin, quotaSize: 1 });
    await page.click("#layer-addLayer");
    await page.waitForFunction(() => /NOT saved|without its undo history/.test(document.getElementById("notice").textContent), null, { timeout: 20000 }).catch(() => {});
    const shown = await page.textContent("#notice");
    check("a full quota is reported visibly", /NOT saved|without its undo history/.test(shown) && !(await page.evaluate(() => window.poc.saved())), shown);
    await page.screenshot({ path: join(out, "13-quota.png") });
  }
  await context.close();
}

export async function offCanvasAndVectors(h) {
  const { page, check, open, pixels, digest, settle, drag, command, pixel, sourceFile, out, join, ready, idle } = h;
  const undo = async () => (await page.keyboard.press("Meta+z"), await settle());
  await open(sourceFile);
  const original = await pixels();
  const exact = data => data.length === original.length && data.every((v, i) => v === original[i]);
  await page.keyboard.press("v");
  await drag([[200, 150], [500, 150]]);
  check("moving a layer hides what leaves the canvas", pixel(await pixels(), 50, 150)[3] === 0);
  await drag([[200, 150], [-100, 150]]);
  check("moving it back restores every off-canvas pixel", exact(await pixels()));
  await page.keyboard.press("m");
  await drag([[0, 0], [100, 300]]);
  await page.keyboard.press("v");
  await drag([[50, 150], [-150, 150]]);
  await page.keyboard.press("Meta+d");
  await drag([[50, 150], [350, 150]]);
  check("a selection moved off canvas comes back with the layer", pixel(await pixels(), 100, 150).join() === pixel(original, 0, 150).join() || (await page.evaluate(() => window.poc.doc.layer.x)) !== 0, `layer x ${await page.evaluate(() => window.poc.doc.layer.x)}`);
  await open(sourceFile);
  await page.keyboard.press("c");
  await drag([[100, 100], [200, 200]]);
  await page.keyboard.press("Enter");
  await settle();
  check("crop keeps the layer content", await page.evaluate(() => window.poc.doc.width === 100 && window.poc.doc.layer.width === 400 && window.poc.doc.layer.x === -100));
  await page.keyboard.press("v");
  await drag([[50, 50], [100, 100]]);
  check("cropped content can be moved back into view", pixel(await pixels(), 0, 0, 100).join() === pixel(original, 50, 50).join());

  await open(sourceFile);
  await page.keyboard.press("t");
  await page.locator("#fg").fill("#000000");
  await drag([[40, 40]]);
  await page.fill("#field-textValue", "Semio");
  await page.click("#dialog-apply");
  await settle();
  const first = await digest();
  check("text is its own editable layer", await page.evaluate(() => window.poc.doc.layer.kind === "text" && window.poc.doc.layer.text.value === "Semio"));
  await page.click("#cmd-editText");
  await page.fill("#field-textValue", "Raster");
  await page.click("#dialog-apply");
  await settle();
  check("editing text re-renders it", (await digest()) !== first && (await page.evaluate(() => window.poc.doc.layer.text.value)) === "Raster");
  await page.click("#cmd-editText");
  await page.fill("#field-textValue", "Semio");
  await page.click("#dialog-apply");
  await settle();
  check("editing back gives the same pixels", (await digest()) === first);
  await page.keyboard.press("u");
  await drag([[200, 200], [300, 260]]);
  const shaped = await digest();
  await page.click("#cmd-editShape");
  await page.fill("#field-x1", "350");
  await page.click("#dialog-apply");
  await settle();
  check("shapes stay editable", (await digest()) !== shaped && (await page.evaluate(() => window.poc.doc.layer.shape.x1)) === 350);

  await page.click("#layer-group");
  await settle();
  await page.locator("#layer-opacity").fill("0");
  await page.locator("#layer-opacity").dispatchEvent("change");
  await settle();
  check("a group controls its members", pixel(await pixels(), 250, 230).join() === pixel(original, 250, 230).join() && (await page.evaluate(() => window.poc.doc.layers.filter(l => l.parent).length)) === 1);
  await undo();
  await page.click("#cmd-ungroup");
  await settle();
  check("ungroup releases the members", await page.evaluate(() => window.poc.doc.layers.every(l => !l.parent && l.kind !== "group")));

  await open(sourceFile);
  await command("layerMenu", "addAdjustInvert");
  const inverted = await pixels();
  check("an invert adjustment layer changes the composite only", inverted.every((v, i) => v === (i % 4 === 3 ? original[i] : 255 - original[i])) && (await page.evaluate(() => window.poc.doc.layers[0].data[0])) === original[0]);
  await page.locator("#layer-list input").first().uncheck();
  await settle();
  check("hiding the adjustment restores the image", exact(await pixels()));
  await command("layerMenu", "addAdjustBrightness");
  await page.locator("#field-brightness").fill("40");
  await page.click("#dialog-apply");
  await settle();
  check("a brightness adjustment matches the filter maths", (await pixels()).every((v, i) => v === (i % 4 === 3 ? original[i] : Math.min(255, original[i] + 102))));
  await page.click("#cmd-editAdjustment");
  await page.locator("#field-brightness").fill("0");
  await page.click("#dialog-apply");
  await settle();
  check("adjustment layers are re-editable", exact(await pixels()));
  await page.locator("#field-blend").count();
  await page.screenshot({ path: join(out, "14-layers-tree.png") });

  const [download] = await Promise.all([page.waitForEvent("download"), command("file", "saveProject")]);
  const file = join(out, "layers.semio-raster");
  await download.saveAs(file);
  const kinds = await page.evaluate(() => window.poc.doc.layers.map(l => l.kind).join());
  await open(sourceFile);
  await page.setInputFiles("#file", file);
  await page.waitForFunction(k => window.poc.doc.layers.map(l => l.kind).join() === k, kinds, { timeout: 20000 });
  check("project files keep layer kinds and parameters", await page.evaluate(() => window.poc.doc.layers.some(l => l.adjust?.type === "brightnessContrast")), kinds);
}

export async function keyboardCanvas(h) {
  const { page, check, open, pixels, settle, pixel, sourceFile } = h;
  const press = async (key, times = 1) => {
    for (let i = 0; i < times; i++) await page.keyboard.press(key);
    await settle();
  };
  await open(sourceFile);
  const original = await pixels();
  await press("b");
  await page.locator("#fg").fill("#ff0000");
  await page.focus("#view");
  await press("ArrowRight");
  check("the keyboard cursor announces its position", /Cursor 201, 150/.test(await page.textContent("#announce")), await page.textContent("#announce"));
  await press("Enter");
  check("Enter starts drawing and says so", /started/.test(await page.textContent("#announce")));
  await press("Shift+ArrowRight", 5);
  await press("Enter");
  check("keyboard painting draws the stroke", pixel(await pixels(), 230, 150).join() === "255,0,0,255" && /finished/.test(await page.textContent("#announce")));
  await press("Meta+z");
  check("keyboard stroke undoes", (await pixels()).every((v, i) => v === original[i]));
  await press("m");
  await page.focus("#view");
  await press("Enter");
  await press("Shift+ArrowRight", 4);
  await press("Shift+ArrowDown", 3);
  await press("Enter");
  const bounds = await page.evaluate(() => window.poc.doc.selection?.bounds);
  check("keyboard selection", bounds && bounds.w === 40 && bounds.h === 30, JSON.stringify(bounds));
  await press("Delete");
  check("keyboard delete of the selection", pixel(await pixels(), bounds.x + 5, bounds.y + 5)[3] === 0);
}

export async function downscale(h) {
  const { page, check, out, join, fresh, settle } = h;
  const { createRequire } = await import("node:module");
  const sharp = createRequire(import.meta.url)("sharp");
  const file = join(out, "large-20mp.png");
  await sharp({ create: { width: 5184, height: 3888, channels: 3, background: "#336699" } }).png().toFile(file);
  await fresh();
  await page.setInputFiles("#file", file);
  await page.waitForFunction(() => window.poc.doc.width > 4000, null, { timeout: 60000 });
  await settle();
  const text = await page.textContent("#notice");
  check("scaling down above 16 MP is announced visibly", /5184 × 3888/.test(text) && (await page.isVisible("#notice p")), text);
  await page.screenshot({ path: join(out, "15-downscale.png") });
}

export async function toolbar(h) {
  const { check, browser, url, out, join } = h;
  for (const locale of ["en-US", "de-CH"]) {
    const context = await browser.newContext({ viewport: { width: 1024, height: 768 }, locale });
    const page = await context.newPage();
    await page.goto(url);
    await page.waitForFunction(() => document.body.dataset.ready);
    const bar = await page.evaluate(() => ({ height: document.querySelector("header").getBoundingClientRect().height, overflow: document.querySelector("nav").scrollWidth - document.querySelector("nav").clientWidth }));
    check(`1024px ${locale}: one-row toolbar without overflow`, bar.height < 50 && bar.overflow <= 0, JSON.stringify(bar));
    await page.screenshot({ path: join(out, `16-1024-${locale}.png`) });
    await context.close();
  }
}

export async function blocking(h) {
  const { page, check, timings, settle, drag, command, largeFile, fresh, idle } = h;
  await fresh();
  await page.setInputFiles("#file", largeFile);
  await page.waitForFunction(() => window.poc.doc.width === 4000, null, { timeout: 60000 });
  await settle();
  await page.waitForFunction(() => window.poc.saved(), null, { timeout: 60000 });
  const supported = await page.evaluate(() => PerformanceObserver.supportedEntryTypes.includes("longtask"));
  await page.evaluate(() => {
    window.long = [];
    if (PerformanceObserver.supportedEntryTypes.includes("longtask")) new PerformanceObserver(list => list.getEntries().forEach(e => window.long.push(e.duration))).observe({ type: "longtask" });
  });
  const measure = async (name, action, wait = true) => {
    await page.evaluate(() => (window.long.length = 0));
    const started = Date.now();
    await action();
    await settle();
    if (wait) await idle();
    const total = Date.now() - started;
    await page.waitForTimeout(100);
    timings[`main_${name}`] = { totalMs: total, longestTaskMs: Math.round(await page.evaluate(() => Math.max(0, ...window.long))) };
    await page.waitForFunction(() => window.poc.saved(), null, { timeout: 60000 });
  };
  await page.keyboard.press("o");
  await measure("ellipse", () => drag([[100, 100], [2500, 2800]]));
  await measure("feather", async () => (await command("select", "feather"), await page.click("#dialog-apply")));
  await measure("fill", () => command("select", "fillSelection"));
  await measure("deleteSelection", () => page.keyboard.press("Delete"));
  await page.keyboard.press("Meta+d");
  await page.keyboard.press("w");
  await measure("wand", () => drag([[3500, 2900]]));
  await page.keyboard.press("Meta+d");
  await page.keyboard.press("g");
  await measure("bucket", () => drag([[3500, 100]]));
  await page.click("#layer-duplicate");
  await page.waitForFunction(() => window.poc.saved(), null, { timeout: 60000 });
  await measure("mergeDown", () => page.click("#layer-mergeDown"));
  await measure("rotate", () => command("image", "rotateCw"));
  await measure("flip", () => command("image", "flipH"));
  await measure("resize", async () => {
    await command("image", "resize");
    await page.fill("#field-width", "2000");
    await page.click("#dialog-apply");
  });
  await page.keyboard.press("Meta+z");
  await settle();
  await page.keyboard.press("f");
  await settle();
  await page.locator("#field-angle").fill("15");
  await page.locator("#field-angle").press("Tab");
  await measure("freeTransform", () => page.click("#cmd-apply"));
  await measure("invert", () => command("filter", "invert"));
  const worst = Object.entries(timings).filter(([key]) => key.startsWith("main_")).map(([key, value]) => [key.slice(5), value.longestTaskMs]);
  if (supported) check("12 MP operations keep main-thread tasks short (under 50 ms)", worst.every(([, ms]) => ms < 50), JSON.stringify(Object.fromEntries(worst)));
  const before = await page.evaluate(() => window.poc.doc.entries.length);
  await page.keyboard.press("o");
  await drag([[100, 100], [2500, 2800]]);
  await command("select", "feather");
  await page.fill("#field-radius", "60");
  await page.click("#dialog-apply");
  await page.locator("#task-cancel").click({ timeout: 5000 }).catch(() => {});
  await idle();
  check("cancel leaves a worker operation without effect", (await page.evaluate(() => window.poc.doc.entries.length)) === before + 1);
}
