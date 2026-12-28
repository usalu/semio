/** 📥️ Re-imports the CAD site's own exports (and given files) in an installed headless Chrome, one fresh store per file: time, new objects and bounds, notices, undo, redo and reload.
 * usage: reimport-run.mjs <url> <formats,|-> [file…]   env PROFILE=<out.cpuprofile> records the guest worker's CPU during the import. */
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { basename } from "node:path";
import { chromium } from "playwright";

const [url, formats = "-", ...files] = process.argv.slice(2);
const strict = process.env.CAD_STRICT_ROUNDTRIP === "1";
const modifier = process.platform === "darwin" ? "Meta" : "Control";
const browser = await chromium.launch({
  channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined),
  headless: true,
  args: [...(process.platform === "darwin" ? ["--use-angle=metal"] : []), "--enable-gpu", "--ignore-gpu-blocklist"],
});
const sleep = ms => new Promise(done => setTimeout(done, ms));

async function session() {
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 }, acceptDownloads: true });
  await context.addInitScript(() => {
    window.__toasts = [];
    new MutationObserver(records => {
      for (const record of records)
        for (const node of record.type === "characterData" ? [record.target.parentElement?.parentElement] : record.addedNodes) {
          const text = (node?.textContent ?? "").trim();
          if (text.length < 900 && text.endsWith("Close") && window.__toasts.at(-1) !== text.slice(0, -5)) window.__toasts.push(text.slice(0, -5));
        }
    }).observe(document, { subtree: true, childList: true, characterData: true });
  });
  const page = await context.newPage();
  const logs = [];
  page.on("console", m => { if (m.type() === "error") logs.push(m.text().slice(0, 400)); });
  const workers = [];
  page.on("pageerror", e => logs.push("pageerror " + e.message));
  return { context, page, logs, workers };
}
const count = page => page.evaluate(() => { const host = document.querySelector("#cad-play-shape .semio-world-3d-host"); return host ? JSON.parse(host.dataset.instancesJson ?? "[]").length : -1; });
async function settled(page, ms = 240000) {
  const start = Date.now();
  let last = -2, since = Date.now();
  for (;;) {
    const n = await count(page);
    if (n !== last) { last = n; since = Date.now(); }
    else if (n > 0 && Date.now() - since > 2500) return n;
    if (Date.now() - start > ms) return n;
    await sleep(100);
  }
}
async function reach(page, wanted, ms, dead) {
  const start = Date.now();
  for (;;) {
    const n = await count(page);
    if (n === wanted || (typeof wanted === "function" && wanted(n))) return { n, ms: Date.now() - start };
    if (Date.now() - start > ms || dead?.()) return { n, ms: -1 };
    await sleep(100);
  }
}
async function open(page) {
  await page.goto(url);
  await page.waitForSelector("#cad-play-shape .semio-world-3d-host[data-instances-json]", { timeout: 120000 });
  return settled(page);
}
async function actions(page, query) {
  const panel = page.locator("#cad-play-shape");
  const search = panel.getByPlaceholder(/Search entries|Einträge suchen/u);
  if (!(await search.isVisible().catch(() => false))) {
    const toggle = panel.locator('[data-slot="window-engagement-overlay"] [data-slot="window-pane-chrome-toggle"]');
    await toggle.focus();
    await page.keyboard.press("Enter");
    await search.waitFor({ state: "visible", timeout: 5000 });
  }
  await search.fill(query);
}
async function exported(s, label) {
  const { page } = s;
  if (label.toLowerCase() === "step") {
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120000 }), s.interaction("Export STEP (exact solids)")]);
    return { name: download.suggestedFilename(), buffer: readFileSync(await download.path()) };
  }
  const panel = page.locator("#cad-play-shape");
  await actions(page, "Export");
  if (!/^[a-z]+$/iu.test(label)) throw new Error("format must be a CAD format id");
  const format = label.toLowerCase();
  const name = new RegExp("^(?:Export\\s+" + format + "\\b.*|" + format + "\\b.*\\bexportieren)$", "iu");
  const action = panel.getByRole("button", { name });
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120000 }), action.click()]);
  return { name: download.suggestedFilename(), buffer: readFileSync(await download.path()) };
}
async function boxes(s) {
  const { buffer } = await exported(s, "OBJ");
  const corners = [], parts = [];
  for (const line of buffer.toString().split("\n")) {
    if (line.startsWith("v ")) corners.push(line.split(/\s+/).slice(1).map(Number));
    else if (/^[og] /.test(line)) parts.push(new Set());
    else if (line.startsWith("f ")) for (const at of line.split(/\s+/).slice(1)) parts.at(-1)?.add(parseInt(at) - 1);
  }
  return parts.map(part => { const own = [...part].map(i => corners[i]); return JSON.stringify([0, 1, 2].map(axis => [+Math.min(...own.map(p => p[axis])).toFixed(2), +Math.max(...own.map(p => p[axis])).toFixed(2)])); });
}
const without = (all, known) => { const rest = [...known]; return all.filter(part => { const at = rest.indexOf(part); if (at < 0) return true; rest.splice(at, 1); return false; }); };
const union = parts => parts.length ? JSON.stringify([0, 1, 2].map(axis => [Math.min(...parts.map(p => JSON.parse(p)[axis][0])), Math.max(...parts.map(p => JSON.parse(p)[axis][1]))])) : "none";

/** 🔬️ Samples the dedicated workers of the page (the guest runs in one) while `work` runs. */
async function profiled(context, page, work) {
  const cdp = await context.newCDPSession(page);
  const sessions = [], waiting = new Map();
  let next = 0;
  cdp.on("Target.attachedToTarget", event => sessions.push(event.sessionId));
  cdp.on("Target.receivedMessageFromTarget", event => { const message = JSON.parse(event.message); waiting.get(`${event.sessionId}:${message.id}`)?.(message.result); });
  const send = (sessionId, method, params = {}) => new Promise(done => { const id = ++next; waiting.set(`${sessionId}:${id}`, done); cdp.send("Target.sendMessageToTarget", { sessionId, message: JSON.stringify({ id, method, params }) }).catch(() => done()); });
  await cdp.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: false, flatten: false });
  await sleep(500);
  for (const id of sessions) { await send(id, "Profiler.enable"); await send(id, "Profiler.setSamplingInterval", { interval: 1000 }); await send(id, "Profiler.start"); }
  const result = await work();
  const profiles = [];
  for (const id of sessions) { const stopped = await send(id, "Profiler.stop"); if (stopped?.profile) profiles.push(stopped.profile); }
  const busy = profile => profile.samples.length - profile.samples.filter(s => profile.nodes.find(n => n.id === s)?.callFrame.functionName === "(idle)").length;
  profiles.sort((a, b) => busy(b) - busy(a));
  writeFileSync(process.env.PROFILE, JSON.stringify(profiles[0] ?? {}));
  return result;
}

async function run(label, source) {
  const s = await session();
  const { context, page, logs } = s;
  try {
    await open(page);
    const file = typeof source === "string" ? { name: basename(source), buffer: readFileSync(source) } : await exported(s, source.format);
    if (process.env.KEEP && typeof source !== "string") writeFileSync(`${process.env.KEEP}/${file.name}`, file.buffer);
    const base = await boxes(s), before = await count(page);
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 20000 }), s.interaction("Import CAD File")]);
    await page.evaluate(() => { window.__toasts.length = 0; });
    const dead = () => logs.some(line => /actor-trapped|import-failed/.test(line));
    const load = async () => { await chooser.setFiles({ name: file.name, mimeType: "application/octet-stream", buffer: file.buffer }); return reach(page, n => n > before, 420000, dead); };
    const landed = process.env.PROFILE ? await profiled(context, page, load) : await load();
    if (landed.ms < 0) {
      if (strict) process.exitCode = 1;
      await sleep(1500);
      console.log(label, JSON.stringify({ bytes: file.buffer.length, failed: true, toasts: await page.evaluate(() => window.__toasts.slice(-2)), errors: logs.slice(0, 2) }));
      return;
    }
    const after = await settled(page);
    const toasts = await page.evaluate(() => [...window.__toasts]);
      const fresh = without(await boxes(s), base);
    await sleep(500);
    await page.evaluate(() => document.activeElement?.blur());
    await page.keyboard.press(`${modifier}+z`);
    const undo = await reach(page, before, 60000, dead);
    await page.keyboard.press(`${modifier}+Shift+z`);
    const redo = await reach(page, after, 60000, dead);
    await sleep(2500);
    const start = Date.now();
    await page.reload();
    await page.waitForSelector("#cad-play-shape .semio-world-3d-host[data-instances-json]", { timeout: 300000 });
    const reloaded = await reach(page, after, 300000);
    if (strict) {
      assert(fresh.length > 0, "The import did not produce bounded geometry");
      assert(undo.ms >= 0 && redo.ms >= 0 && reloaded.ms >= 0, "Round-trip undo, redo or reload did not reach its expected count");
      assert.deepEqual(logs, [], "Unexpected browser errors during the round-trip");
    }
    console.log(label, JSON.stringify({ bytes: file.buffer.length, importMs: landed.ms, objects: `${before}->${after}`, fresh: fresh.length, bounds: union(fresh), undo: undo.ms < 0 ? `stays ${undo.n}` : `${undo.n} in ${undo.ms} ms`, redo: redo.ms < 0 ? `stays ${redo.n}` : `${redo.n} in ${redo.ms} ms`, reload: reloaded.ms < 0 ? `shows ${reloaded.n}` : `${reloaded.n} in ${Date.now() - start} ms`, toasts: toasts.slice(-2), errors: logs.slice(0, 2) }));
  } catch (error) {
    if (strict) process.exitCode = 1;
    console.log(label, "SCRIPT", error.message.slice(0, 300), logs.slice(0, 3));
  } finally {
    await context.close();
  }
}

/** 🖼️ Checks downloaded pictures through the browser's image and XML decoders. */
async function runPicture(format) {
  const s = await session();
  const { context, page, logs } = s;
  try {
    await open(page);
    const file = await exported(s, format);
    assert.ok(file.name.toLowerCase().endsWith("." + format), "The picture has the wrong extension");
    if (format === "png") {
      assert.equal(file.buffer.subarray(0, 8).toString("hex"), "89504e470d0a1a0a", "Invalid PNG signature");
    }
    const picture = await page.evaluate(async ({ format, content }) => {
      const bytes = Uint8Array.from(atob(content), character => character.charCodeAt(0));
      const mime = format === "svg" ? "image/svg+xml" : "image/png";
      let shapes = 0;
      if (format === "svg") {
        const document = new DOMParser().parseFromString(new TextDecoder().decode(bytes), mime);
        if (document.documentElement.namespaceURI !== "http://www.w3.org/2000/svg" || document.querySelector("parsererror")) {
          throw new Error("Invalid SVG document");
        }
        shapes = document.querySelectorAll("path,line,polyline,polygon,rect,circle,ellipse").length;
        if (shapes === 0) throw new Error("The SVG has no drawn geometry");
      }
      const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
      try {
        const image = new Image();
        image.src = url;
        await image.decode();
        const canvas = new OffscreenCanvas(128, 128);
        const context = canvas.getContext("2d", { willReadFrequently: true });
        context.drawImage(image, 0, 0, canvas.width, canvas.height);
        const pixels = context.getImageData(0, 0, canvas.width, canvas.height).data;
        const colors = new Set(new Uint32Array(pixels.buffer));
        return { width: image.naturalWidth, height: image.naturalHeight, colors: colors.size, shapes };
      } finally {
        URL.revokeObjectURL(url);
      }
    }, { format, content: file.buffer.toString("base64") });
    assert.ok(picture.width >= 16 && picture.height >= 16 && picture.colors > 1, "The exported picture contains no visible drawing");
    assert.deepEqual(logs, [], "Unexpected browser errors during picture export");
    console.log(format, JSON.stringify({ bytes: file.buffer.length, ...picture }));
  } catch (error) {
    if (strict) process.exitCode = 1;
    console.log(format, "SCRIPT", error.message.slice(0, 300), logs.slice(0, 3));
  } finally {
    await context.close();
  }
}

if (formats !== "-") for (const format of formats.split(",")) {
  if (format === "png" || format === "svg") await runPicture(format);
  else await run(format, { format });
}
for (const file of files) await run(basename(file), file);
await browser.close();
