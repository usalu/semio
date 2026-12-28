/** ⏱️ Measures the served Draw editor on generated documents and writes `../⏱️speed.md`; budgets and limits are data in `speed.budgets.json`. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import { dirname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";

const kit = dirname(fileURLToPath(import.meta.url)), ticket = dirname(kit), repo = resolve(kit, "../../../../../../../..");
const browserTests = join(repo, "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const args = process.argv.slice(2);
const flag = (name, fallback) => { const index = args.indexOf(name); return index < 0 ? fallback : args[index + 1]; };
const data = JSON.parse(readFileSync(join(kit, "speed.budgets.json"), "utf8"));
const shared = JSON.parse(readFileSync(join(browserTests, "🔣️.json"), "utf8"));
const scratch = args.includes("--out") ? resolve(flag("--out")) : undefined;
const out = scratch ?? join(ticket, "🗑️generated/speed"), table = join(scratch ?? ticket, "⏱️speed.md");
const sizes = flag("--sizes") ? flag("--sizes").split(",").map(Number) : data.sizes;
const timeouts = { ...data.timeouts };
for (const [name, key] of [["--size-timeout", "perSizeMs"], ["--load-timeout", "loadMs"], ["--operation-timeout", "operationMs"], ["--boot-timeout", "bootMs"]]) if (args.includes(name)) timeouts[key] = Number(flag(name));
const mod = process.platform === "darwin" ? "Meta" : "Control";
const operations = [["import", "open: visible and usable"], ["complete", "whole document drawn (fit view)"], ["idle", "idle"], ["dragOne", "drag one object"], ["dragSelected", "drag the selected block"], ["zoom", "zoom (Ctrl+wheel)"], ["pan", "pan (middle drag)"], ["selectAll", "select all"], ["recolour", "recolour the selected block"], ["undo", "undo the recolour"], ["hide", "hide the imported layer"], ["exportSvg", "export SVG"], ["exportPdf", "export PDF"], ["memory", "tab memory"]];
const CELL = 24, BLOCK = 10, MARKER = "#ff00ff", TARGET = "#00ffff";

//#region 🔖️Fixture
const random = seed => () => { let t = seed += 0x6d2b79f5; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const colours = ["#2458a6", "#2f8f5b", "#b4532a", "#6b4fa3", "#9a8a1f", "#3a3f4a"];
const fixture = (count, seed) => {
  const next = random(seed + count), pick = () => colours[Math.floor(next() * colours.length)];
  const columns = Math.max(BLOCK + 6, Math.ceil(Math.sqrt(count * 1.35))), reserved = BLOCK + 3, shapes = [], tally = { rect: 0, path: 0, text: 0, group: 0, gradient: 0 };
  const rect = (x, y, w, h, fill) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${fill}"/>`;
  const path = (x, y, fill) => `<path d="M ${x} ${y + 20} C ${x + 4} ${y} ${x + 16} ${y} ${x + 20} ${y + 20} L ${x + 10} ${y + 14} Z" fill="${fill}" stroke="#222222" stroke-width="1"/>`;
  let made = 0, rows = 0;
  for (let index = 0; index < Math.min(count, BLOCK * BLOCK); index++, made++) {
    const x = (2 + index % BLOCK) * CELL, y = (2 + Math.floor(index / BLOCK)) * CELL, plain = index % 2 === 0;
    shapes.push(plain ? rect(x, y, 20, 20, pick()) : path(x, y, pick()));
    tally[plain ? "rect" : "path"]++;
    rows = Math.max(rows, 3 + Math.floor(index / BLOCK));
  }
  for (let slot = 0; made < count; slot++) {
    const column = slot % columns, row = Math.floor(slot / columns);
    if (column < reserved && row < reserved) continue;
    const x = column * CELL, y = row * CELL + CELL, roll = next();
    rows = Math.max(rows, row + 2);
    if (roll < 0.1 && count - made >= 3) { shapes.push(`<g>${rect(x, y, 9, 20, pick())}${path(x, y, pick())}</g>`); tally.group++; tally.rect++; tally.path++; made += 3; }
    else if (roll < 0.25) { shapes.push(`<text x="${x}" y="${y + 14}" font-size="10" fill="${pick()}">t${made}</text>`); tally.text++; made++; }
    else if (roll < 0.5) { shapes.push(path(x, y, pick())); tally.path++; made++; }
    else { const graded = tally.rect % 37 === 5; shapes.push(rect(x, y, 20, 20, graded ? `url(#g${tally.gradient % 3})` : pick())); tally.rect++; if (graded) tally.gradient++; made++; }
  }
  const width = columns * CELL, side = Math.round(width * 0.06), height = rows * CELL + side + 2 * CELL;
  const target = { x: Math.round(width / 2), y: height - side - CELL, side };
  const mark = Math.max(CELL / 2, Math.round(width / 120));
  const stops = [["#f2c94c", "#2d9cdb"], ["#eb5757", "#6fcf97"], ["#bb6bd9", "#f2994a"]].map(([a, b], i) => `<linearGradient id="g${i}"><stop offset="0" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`).join("");
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}"><defs>${stops}</defs>${shapes.join("")}${rect(target.x, target.y, side, side, TARGET)}${rect(0, 0, mark, mark, MARKER)}${rect(width - mark, height - mark, mark, mark, MARKER)}</svg>`;
  return { svg, count, width, height, mark, target, tally, bytes: Buffer.byteLength(svg), layers: made + 4 };
};
//#endregion 🔖️Fixture

//#region 🔖️Measures
const round = value => value === undefined ? undefined : Math.round(value * 10) / 10;
const stats = (list, tolerance = data.vsyncToleranceMs) => {
  if (!list.length) return undefined;
  const sorted = [...list].sort((a, b) => a - b), at = share => sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * share) - 1)];
  return { frames: list.length, medianMs: round(at(0.5)), p95Ms: round(at(0.95)), longestMs: round(sorted.at(-1)), over16: list.filter(value => value > 16.7 + tolerance).length, over16Strict: list.filter(value => value > 16.7).length, over33: list.filter(value => value > 33).length };
};
const probeScript = () => {
  const probe = window.__speed = { frames: [], paints: [], inputs: [], long: [], last: 0, dirty: false, on: false };
  const contexts = [window.CanvasRenderingContext2D, window.OffscreenCanvasRenderingContext2D].filter(Boolean);
  for (const context of contexts) for (const name of ["fill", "stroke", "fillRect", "drawImage", "fillText", "putImageData"]) {
    const original = context.prototype[name];
    context.prototype[name] = function (...list) { if (this.canvas === probe.canvas) probe.dirty = true; return original.apply(this, list); };
  }
  const tick = now => { if (!probe.canvas?.isConnected) probe.canvas = document.querySelector('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas'); if (probe.on) { if (probe.last) probe.frames.push(now - probe.last); if (probe.dirty) probe.paints.push(now); } probe.last = now; probe.dirty = false; requestAnimationFrame(tick); };
  requestAnimationFrame(tick);
  for (const type of ["pointermove", "wheel"]) addEventListener(type, () => { if (probe.on) probe.inputs.push(performance.now()); }, { capture: true, passive: true });
  try { new PerformanceObserver(list => { if (probe.on) for (const entry of list.getEntries()) probe.long.push(entry.duration); }).observe({ type: "longtask" }); } catch {}
};
const record = async (page, act) => {
  await page.evaluate(() => new Promise(done => requestAnimationFrame(() => { Object.assign(window.__speed, { frames: [], paints: [], inputs: [], long: [], on: true }); done(); })));
  await act();
  const seen = await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() => { const p = window.__speed; p.on = false; done({ frames: p.frames, paints: p.paints, inputs: p.inputs, long: p.long }); }))));
  const moving = seen.paints.filter(at => at >= seen.inputs[0] && at <= seen.inputs.at(-1) + 50);
  const gaps = moving.slice(1).map((at, index) => at - moving[index]);
  const lags = seen.inputs.flatMap(at => { const paint = seen.paints.find(value => value >= at); return paint === undefined ? [] : [paint - at]; });
  return { main: stats(seen.frames), paint: stats(gaps), inputToPaint: stats(lags), inputs: seen.inputs.length, longTasks: seen.long.length, longestTaskMs: round(Math.max(0, ...seen.long)) };
};
const load = () => {
  let builders;
  try { builders = execFileSync("ps", ["-Ao", "comm"], { encoding: "utf8" }).split("\n").filter(line => /(^|\/)(cargo|rustc|wasm-opt)$/.test(line.trim())).length; } catch { builders = undefined; }
  return { at: new Date().toISOString(), loadavg: os.loadavg().map(round), cpus: os.cpus().length, freeGb: round(os.freemem() / 2 ** 30), totalGb: round(os.totalmem() / 2 ** 30), builders };
};
const residentMb = async (browser) => {
  const session = await browser.newBrowserCDPSession();
  try {
    const pids = (await session.send("SystemInfo.getProcessInfo")).processInfo.filter(entry => entry.type === "renderer").map(entry => entry.id);
    const sizes = pids.map(pid => process.platform === "win32"
      ? Number(execFileSync("powershell", ["-NoProfile", "-Command", `(Get-Process -Id ${pid}).WorkingSet64`], { encoding: "utf8" })) / 2 ** 20
      : Number(execFileSync("ps", ["-o", "rss=", "-p", String(pid)], { encoding: "utf8" })) / 1024);
    return round(Math.max(0, ...sizes));
  } finally { await session.detach(); }
};
const buildMode = (urls, wasm) => {
  const dev = urls.some(url => /\/@vite\/client|\/node_modules\/\.vite\/|\/@fs\/|\/@react-refresh/.test(url));
  const profiles = [...new Set([...wasm.keys()].flatMap(url => decodeURIComponent(url).match(/(?:^|[/_-])(prototype|release|debug|wasm-dev|wasm-release)(?=[/_.-]|$)/g) ?? []).map(found => found.replace(/^[/_-]/, "")))];
  const draw = [...wasm].filter(([url]) => /draw/i.test(decodeURIComponent(url))).reduce((total, [, bytes]) => total + bytes, 0);
  return `frontend: ${urls.length ? dev ? "Vite dev server" : "bundled (no Vite dev client)" : "unknown"}; wasm path profile: ${profiles.join(", ") || "not stated in the URLs"}; ${wasm.size} wasm files, Draw ${round(draw / 2 ** 20)} MB`;
};
//#endregion 🔖️Measures

//#region 🔖️Session
const within = async (ms, what, promise) => {
  let timer;
  try { return await Promise.race([promise, new Promise((_, reject) => { timer = setTimeout(() => reject(Error(`${what} exceeded ${ms} ms`)), ms); })]); }
  finally { clearTimeout(timer); }
};
const measure = async (runtime, url, size, report, save) => {
  const made = fixture(size, data.seed), row = report.sizes[size] = { fixture: { ...made, svg: undefined }, load: load(), operations: {}, errors: [] };
  const server = await runtime.chromium.launchServer({ headless: !args.includes("--headed"), ...(process.env.WALK_CHANNEL && { channel: process.env.WALK_CHANNEL }), args: args.includes("--software") ? ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] : ["--enable-gpu", "--ignore-gpu-blocklist", "--enable-unsafe-webgpu"] });
  report.browserPid = server.process().pid;
  const urls = [], wasm = new Map();
  let page, browser;
  const run = async () => {
    browser = await runtime.chromium.connect(server.wsEndpoint());
    const context = await browser.newContext({ locale: "en", viewport: { width: 1600, height: 1000 }, deviceScaleFactor: 1, acceptDownloads: true });
    await context.addInitScript(probeScript);
    await context.addInitScript(() => { window.showOpenFilePicker = undefined; window.showSaveFilePicker = undefined; });
    report.pickers = "REAL FILE PICKERS SWITCHED OFF (download link and upload field walked instead)";
    console.log(`[speed] ${report.pickers}`);
    page = await context.newPage();
    const cdp = await context.newCDPSession(page);
    page.setDefaultTimeout(timeouts.operationMs);
    await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
    context.on("request", request => urls.push(request.url()));
    context.on("response", response => { if (response.url().split("?")[0].endsWith(".wasm")) wasm.set(response.url().split("?")[0], Number(response.headers()["content-length"] ?? 0)); });
    page.on("pageerror", error => row.errors.push(String(error).slice(0, 300)));
    page.on("crash", () => row.errors.push("page crashed"));
    page.on("console", message => { if (message.type() === "error" || message.text().includes("refused: dispatch-failed")) row.errors.push(message.text().slice(0, 300)); });
    const byId = id => page.locator(`[id="${id}"]`).first();
    const surface = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first(), canvas = surface.locator("canvas").first();
    const shot = () => canvas.screenshot({ timeout: timeouts.operationMs });
    const settle = async (quiet = 500) => { let previous = await shot(), since = performance.now(); const began = since; for (;;) { await delay(100); const next = await shot(); if (!next.equals(previous)) { previous = next; since = performance.now(); } else if (performance.now() - since >= quiet) return { bitmap: next, lastChangeAt: since }; if (performance.now() - began > timeouts.operationMs) throw Error("The canvas never settled"); } };
    const effect = async act => {
      const before = (await settle()).bitmap;
      let changedMs, settledMs;
      const frames = await record(page, async () => {
        const started = performance.now();
        await act();
        while ((await shot()).equals(before)) { if (performance.now() - started > timeouts.operationMs) throw Error("No visible effect on the canvas"); await delay(20); }
        changedMs = round(performance.now() - started);
        settledMs = round((await settle()).lastChangeAt - started);
      });
      return { changedMs, settledMs, ...frames };
    };
    const key = async chord => { await surface.focus(); await page.keyboard.press(chord); };
    const marks = async (bitmap, hex) => {
      const image = await runtime.canvas.loadImage(bitmap), target = runtime.canvas.createCanvas(image.width, image.height).getContext("2d");
      target.drawImage(image, 0, 0);
      const pixels = target.getImageData(0, 0, image.width, image.height).data, wanted = [1, 3, 5].map(at => parseInt(hex.slice(at, at + 2), 16)), found = [];
      for (let index = 0; index < pixels.length; index += 4) if (wanted.every((value, channel) => Math.abs(pixels[index + channel] - value) <= 40)) found.push([(index / 4) % image.width, Math.floor(index / 4 / image.width)]);
      return found;
    };
    const centre = list => [list.reduce((sum, p) => sum + p[0], 0) / list.length, list.reduce((sum, p) => sum + p[1], 0) / list.length];
    const bothMarkers = found => found.length >= 2 && Math.max(...found.map(p => p[0] + p[1])) - Math.min(...found.map(p => p[0] + p[1])) > 200;
    let toScreen;
    const calibrate = async () => {
      const found = await marks((await settle()).bitmap, MARKER), box = await canvas.boundingBox();
      assert(bothMarkers(found), "Both corner markers are not on the canvas: the document is cut or blank");
      const middle = (Math.min(...found.map(p => p[0] + p[1])) + Math.max(...found.map(p => p[0] + p[1]))) / 2;
      const first = centre(found.filter(p => p[0] + p[1] < middle)), last = centre(found.filter(p => p[0] + p[1] >= middle));
      const scale = [(last[0] - first[0]) / (made.width - made.mark), (last[1] - first[1]) / (made.height - made.mark)];
      toScreen = (x, y) => [box.x + first[0] + (x - made.mark / 2) * scale[0], box.y + first[1] + (y - made.mark / 2) * scale[1]];
    };
    const mouse = (type, [x, y], extra = {}) => cdp.send("Input.dispatchMouseEvent", { type, x, y, ...extra });
    const paced = async (count, send) => { const sent = [], started = performance.now(); for (let step = 0; step < count; step++) { sent.push(send(step)); await delay(Math.max(0, started + (step + 1) * data.drive.intervalMs - performance.now())); } await within(timeouts.operationMs, "Input delivery", Promise.all(sent)); };
    const swing = step => { const phase = step / data.drive.steps * 4; return data.drive.amplitudePx * (phase < 1 ? phase : phase < 3 ? 2 - phase : phase - 4); };
    const drag = async (from, button = "left") => {
      const buttons = button === "left" ? 1 : 4, rest = [from[0] + 40, from[1] + 24], before = (await settle()).bitmap;
      let settledMs;
      await page.mouse.move(...from);
      const frames = await record(page, async () => {
        await mouse("mousePressed", from, { button, buttons, clickCount: 1 });
        await paced(data.drive.steps, step => mouse("mouseMoved", [from[0] + swing(step), from[1] + swing(step) / 2], { button, buttons }));
        const released = performance.now();
        await mouse("mouseMoved", rest, { button, buttons });
        await mouse("mouseReleased", rest, { button, buttons: 0, clickCount: 1 });
        const after = await settle();
        assert(!after.bitmap.equals(before), "The drag left the canvas unchanged");
        settledMs = round(Math.max(0, after.lastChangeAt - released));
      });
      return { settledAfterReleaseMs: settledMs, ...frames };
    };
    const selected = async () => {
      const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
      if (!await status.isVisible()) await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click();
      return Number((await status.textContent()).match(/(\d+) (?:selected|ausgewählt)/)?.[1]);
    };
    const restore = async () => { await key(`${mod}+z`); await settle(); };
    const step = async (id, body) => {
      const started = performance.now();
      try { row.operations[id] = await within(id === "import" ? timeouts.loadMs : timeouts.operationMs * 2, id, body()); }
      catch (error) {
        row.operations[id] = { failed: String(error.message ?? error).split("\n")[0].slice(0, 300), afterMs: round(performance.now() - started) };
        await page.screenshot({ path: join(out, `${size}-${id}.png`), timeout: 10000 }).catch(() => undefined);
        await within(10000, "The page no longer answers", page.evaluate(() => 1));
        await page.mouse.up().catch(() => undefined);
        await page.keyboard.press("Escape").catch(() => undefined);
      }
      console.log(`[speed] ${size} ${id} ${row.operations[id].failed ?? "ok"}`);
      save();
      return !row.operations[id].failed;
    };

    await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: timeouts.bootMs });
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: timeouts.bootMs });
    assert.equal(await page.evaluate(() => document.documentElement.dataset.semioOsReady), shared.ready, "The editor did not report ready");
    row.gpu = await page.evaluate(() => { const gl = document.createElement("canvas").getContext("webgl"); const info = gl?.getExtension("WEBGL_debug_renderer_info"); return info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : "unknown"; });
    await byId("playground.navbar.fixture").click();
    await page.getByRole("option", { name: shared.blankExample.labels.en, exact: true }).click();
    for (const panel of ["artifact", "inspection"]) if (!await page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${panel}"]`).first().isVisible()) await page.locator(`button[id="framework.panel.${panel}"]`).first().click();
    await canvas.waitFor({ state: "visible" });
    await delay(6000);
    await page.locator("[data-semio-document-switch]").waitFor({ state: "detached" });
    row.build = buildMode(urls, wasm);

    const open = await step("import", async () => {
      const command = await runtime.commands.openCommandRow(page, { ...shared.exportCommand, command: "importDocument", category: "transfer" });
      const [chooser] = await Promise.all([page.waitForEvent("filechooser"), command.click()]);
      await settle();
      let visibleMs, settledMs, usableMs, peakRendererRssMb = 0, sampling = true;
      const sampled = (async () => {
        while (sampling) {
          peakRendererRssMb = Math.max(peakRendererRssMb, (await residentMb(browser).catch(() => undefined)) ?? 0);
          await delay(100);
        }
      })();
      const frames = await record(page, async () => {
        const started = performance.now();
        await chooser.setFiles({ name: `speed-${size}.svg`, mimeType: "image/svg+xml", buffer: Buffer.from(made.svg) });
        for (;;) {
          if ((await marks(await shot(), MARKER)).length >= 2) break;
          if (performance.now() - started > timeouts.loadMs - 5000) throw Error(`Not visible; ${row.errors.at(-1) ?? "no console error"}`);
          await delay(50);
        }
        visibleMs = round(performance.now() - started);
        settledMs = round((await settle(1000)).lastChangeAt - started);
        await surface.focus();
        const before = await shot(), asked = performance.now();
        await page.keyboard.press(`${mod}+a`);
        while ((await shot()).equals(before) && performance.now() - asked < timeouts.operationMs) await delay(20);
        usableMs = performance.now() - asked < timeouts.operationMs ? round(settledMs + performance.now() - asked) : undefined;
      });
      sampling = false;
      await sampled;
      await key(`${mod}+Shift+a`);
      return { visibleMs, settledMs, usableMs, peakRendererRssMb: peakRendererRssMb || undefined, ...frames };
    });
    row.build = buildMode(urls, wasm);
    if (open) {
      await selected().catch(() => undefined);
      await key("Shift+1");
      await step("complete", async () => { assert(bothMarkers(await marks((await settle()).bitmap, MARKER)), `The last of ${made.layers} layers is not drawn: the document is cut or blank; ${row.errors.at(-1) ?? "no console error"}`); return {}; });
      await key("a");
      await step("idle", async () => record(page, () => delay(2000)));
      await step("dragOne", async () => { await calibrate(); const result = await drag(toScreen(made.target.x + made.target.side / 2, made.target.y + made.target.side / 2)); await restore(); return result; });
      const pickBlock = async () => {
        await calibrate();
        const edge = (2 + BLOCK) * CELL + CELL / 2;
        await page.mouse.move(...toScreen(1.5 * CELL, 1.5 * CELL));
        await page.mouse.down();
        await page.mouse.move(...toScreen(edge, edge), { steps: 8 });
        await page.mouse.up();
        await settle();
        const count = await selected();
        assert(count > 0, "The marquee selected nothing");
        return count;
      };
      await step("dragSelected", async () => { const count = await pickBlock(); await calibrate(); const result = await drag(toScreen(2 * CELL + 10, 2 * CELL + 10)); await restore(); return { selected: count, ...result }; });
      await step("zoom", async () => {
        await page.mouse.move(...toScreen(made.width / 2, made.height / 2));
        const at = toScreen(made.width / 2, made.height / 2);
        const frames = await record(page, () => paced(data.drive.steps, turn => mouse("mouseWheel", at, { deltaX: 0, deltaY: turn % 60 < 30 ? -16 : 16, modifiers: 2 })));
        await key("Shift+1");
        await settle();
        return frames;
      });
      await step("pan", async () => { await calibrate(); const result = await drag(toScreen(made.width / 2, made.height / 2), "middle"); await key("Shift+1"); await settle(); return result; });
      await step("selectAll", async () => { await key(`${mod}+Shift+a`); const result = await effect(() => key(`${mod}+a`)); return { selected: await selected(), ...result }; });
      const recoloured = await step("recolour", async () => {
        await key(`${mod}+Shift+a`);
        const count = await pickBlock(), field = byId("drawing-inspector.fillColor.input");
        await field.waitFor({ state: "visible" });
        return { selected: count, ...await effect(async () => { await field.fill("#e0401f"); await field.blur(); }) };
      });
      if (recoloured) await step("undo", () => effect(() => key(`${mod}+z`)));
      else row.operations.undo = { failed: "not run: the recolour before it failed" };
      await step("hide", async () => { await key(`${mod}+Shift+a`); await key(`${mod}+a`); await settle(); const result = await effect(() => key(`${mod}+Shift+h`)); await restore(); return result; });
      for (const format of ["SVG", "PDF"]) await step(format === "SVG" ? "exportSvg" : "exportPdf", async () => {
        await key(`${mod}+Shift+a`);
        const form = await runtime.commands.openCommandForm(page, shared.exportCommand);
        await form.arg("format").click();
        await page.getByRole("option", { name: format, exact: true }).click();
        let downloadedMs, bytes;
        const frames = await record(page, async () => {
          const started = performance.now();
          const [download] = await Promise.all([page.waitForEvent("download"), form.execute.click()]);
          assert.equal(await download.failure(), null);
          downloadedMs = round(performance.now() - started);
          const path = join(out, `${size}.${format.toLowerCase()}`);
          await download.saveAs(path);
          bytes = readFileSync(path).length;
        });
        assert(bytes > 0, "Empty download");
        return { downloadedMs, bytes, ...frames };
      });
    }
    await step("memory", async () => {
      const agent = await page.evaluate(async () => crossOriginIsolated && performance.measureUserAgentSpecificMemory ? Promise.race([performance.measureUserAgentSpecificMemory().then(value => value.bytes), new Promise(done => setTimeout(done, 30000))]) : undefined);
      await cdp.send("Performance.enable");
      const heap = (await cdp.send("Performance.getMetrics")).metrics.find(entry => entry.name === "JSHeapUsedSize")?.value;
      return { rendererRssMb: await residentMb(browser), pageAndWorkersMb: agent === undefined ? undefined : round(agent / 2 ** 20), mainJsHeapMb: round(heap / 2 ** 20) };
    });
  };
  try { await within(timeouts.perSizeMs, `Size ${size}`, run()); }
  catch (error) {
    row.aborted = String(error.message ?? error).split("\n")[0].slice(0, 300);
    await page?.screenshot({ path: join(out, `${size}-aborted.png`), timeout: 10000 }).catch(() => undefined);
    console.log(`[speed] ${size} aborted: ${row.aborted}`);
  } finally {
    row.loadAfter = load();
    row.build ??= buildMode(urls, wasm);
    await within(15000, "Browser close", browser ? browser.close().then(() => server.close()) : server.close()).catch(() => server.kill().catch(() => undefined));
    save();
  }
};
//#endregion 🔖️Session

//#region 🔖️Table
const cell = value => String(value ?? "–").replaceAll("|", "\\|").replaceAll("<", "&lt;").replace(/\s+/g, " ");
const frameValue = result => result?.main && Math.max(result.main.p95Ms, result.paint?.p95Ms ?? 0);
const verdict = (budget, report, tolerance = data.vsyncToleranceMs) => {
  const row = report.sizes[budget.size], result = row?.operations[budget.operation];
  if (!row) return ["not run", "–"];
  if (!result || result.failed) return ["missed", result?.failed ?? row.aborted ?? "operation not reached"];
  if (budget.frame && !result.paint) return ["not measured", `main thread p95 ${result.main?.p95Ms ?? "–"} ms, no canvas repaints seen`];
  const value = budget.frame ? frameValue(result) : result[budget.metric];
  return [value < budget.below + (budget.frame ? tolerance : 0) ? "met" : "missed", `${value} ms`];
};
const describe = (id, result) => {
  if (!result) return "not run";
  if (result.failed) return `FAILED: ${result.failed}`;
  if (id === "memory") return `renderer RSS ${result.rendererRssMb} MB, page and workers ${result.pageAndWorkersMb ?? "not available"} MB, main JS heap ${result.mainJsHeapMb} MB`;
  return ["selected", "visibleMs", "usableMs", "peakRendererRssMb", "changedMs", "settledMs", "settledAfterReleaseMs", "downloadedMs", "bytes"].filter(key => result[key] !== undefined).map(key => `${key} ${result[key]}`).join(", ") || "–";
};
const frames = entry => entry ? `${entry.medianMs} / ${entry.p95Ms} / ${entry.longestMs} ms, ${entry.over16} (strict ${entry.over16Strict}) / ${entry.over33} of ${entry.frames}` : "–";
const sizeOutcome = row => {
  if (!row) return "not run";
  const failed = [...(row.aborted ? [`aborted: ${row.aborted}`] : []), ...operations.filter(([id]) => row.operations[id]?.failed).map(([id]) => `${id}: ${row.operations[id].failed}`)];
  if (!failed.length && !row.operations.memory) return "FAILED: the run did not finish";
  return failed.length ? `FAILED (${failed.length}): ${failed.slice(0, 3).join("; ")}` : "every operation answered";
};
const measured = report => [...new Set([...data.sizes, ...Object.keys(report.sizes).map(Number)])].sort((a, b) => a - b);
const writeTable = report => {
  const lines = ["# ⏱️ Draw speed", "", "Generated by `🚶️walk-kit/speed.mjs`; do not edit. Run: `zsh 🚶️walk-kit/speed.sh <origin> [--sizes 100,1000] [--software] [--headed]`.", "",
    report.at ? `Run ${report.at}, ${report.url}, ${report.platform}.` : "**Not run.**", "",
    "Frame columns: median / p95 / longest, then frames above 16.7 ms (plus the jitter tolerance; in brackets the strict count, tolerance 0) / 33 ms. `usableMs` is the settle time plus the answer time of a first select all. `main` is the requestAnimationFrame interval of the page, `canvas` the interval between frames that repainted the drawing canvas while input moved, `input` the delay from a pointer or wheel event to the next repaint. A frame budget takes the worse of the main and canvas p95" + ` (tolerance ${data.vsyncToleranceMs} ms for vsync jitter); the strict column judges the same number with tolerance 0. Times ending in Ms include screenshot polling (roughly 20–150 ms).`, "",
    "## Sizes", "", "| objects | outcome |", "|---|---|",
    ...measured(report).map(size => `| ${size} | ${cell(sizeOutcome(report.sizes[size]))} |`), "",
    "## Budgets", "", `| budget | size | limit | result (tolerance ${data.vsyncToleranceMs} ms) | strict (tolerance 0) | measured |`, "|---|---|---|---|---|---|",
    ...data.budgets.map(budget => { const [result, value] = verdict(budget, report), [strict] = verdict(budget, report, 0); return `| ${budget.id} | ${budget.size} | &lt; ${budget.below} ms | ${result} | ${strict} | ${cell(value)} |`; })];
  for (const size of measured(report)) {
    const row = report.sizes[size];
    lines.push("", `## ${size} objects`, "");
    if (!row) { lines.push("Not run."); continue; }
    const { tally, layers, bytes } = row.fixture, at = value => value && `load ${value.loadavg.join(" ")} on ${value.cpus} CPUs, ${value.freeGb} of ${value.totalGb} GB free, ${value.builders ?? "?"} compiler processes`;
    lines.push(`Fixture: ${tally.rect} rectangles, ${tally.path} paths, ${tally.text} texts, ${tally.group} groups, ${tally.gradient} gradient fills; ${layers} layers with the wrapper group and 3 harness rectangles; SVG ${bytes} bytes.`,
      `Build: ${row.build}. GPU: ${row.gpu ?? "unknown"}.`, `Machine before: ${at(row.load)}; after: ${at(row.loadAfter) ?? "–"}.`);
    if (row.aborted) lines.push("", `**Aborted:** ${cell(row.aborted)}`);
    lines.push("", "| operation | result | main | canvas | input | long tasks |", "|---|---|---|---|---|---|",
      ...operations.map(([id, name]) => { const result = row.operations[id]; return `| ${name} | ${cell(describe(id, result))} | ${frames(result?.main)} | ${frames(result?.paint)} | ${frames(result?.inputToPaint)} | ${result?.longTasks === undefined ? "–" : `${result.longTasks}, longest ${result.longestTaskMs} ms`} |`; }));
    if (row.errors.length) lines.push("", `Console errors (${row.errors.length}, first distinct):`, "", ...[...new Set(row.errors)].slice(0, 5).map(text => `- ${cell(text)}`));
  }
  writeFileSync(table, `${lines.join("\n")}\n`);
};
//#endregion 🔖️Table

if (args.includes("--table")) { writeTable({ sizes: {} }); console.log(`empty table written to ${table}`); process.exit(0); }
assert(flag("--serve"), "--serve <origin> required (or --table)");
const url = new URL(flag("--serve"));
url.searchParams.set("plugin", "draw");
mkdirSync(out, { recursive: true });
const require = createRequire(join(browserTests, "🧭️journeys.mjs"));
const runtime = { chromium: require("playwright").chromium, canvas: require("@napi-rs/canvas"), commands: await import(pathToFileURL(join(browserTests, "🎛️commands.mjs")).href) };
const report = { at: new Date().toISOString(), url: url.href, platform: `${os.type()} ${os.release()} ${os.arch()}`, sizes: {} };
const save = () => { writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2)); writeTable(report); };
for (const size of sizes) {
  try { await measure(runtime, url, size, report, save); }
  catch (error) { report.sizes[size] ??= { fixture: { ...fixture(size, data.seed), svg: undefined }, load: load(), operations: {}, errors: [], build: "unknown" }; report.sizes[size].aborted = String(error.message ?? error).split("\n")[0]; save(); }
}
if (sizes.some(size => sizeOutcome(report.sizes[size]) !== "every operation answered") || data.budgets.some(budget => sizes.includes(budget.size) && verdict(budget, report)[0] !== "met")) process.exitCode = 1;
