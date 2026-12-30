/** 🎰️ Repeats one slider case on a fresh browser profile per run and records value, drawing and notices: `fallback-cases.mjs <2d|3d> <one|rapid|early> <runs> <out.jsonl>`; serve with `site-serve.py` on 127.0.0.1:6199. */
import { createRequire } from "node:module";
import { appendFileSync } from "node:fs";
const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const { chromium } = require("playwright-core");
const [editor, kind, runs, out] = process.argv.slice(2);
const two = editor === "2d";
const label = two ? "Width" : "Column Height";
const region = two ? { x0: 92, x1: 142, y0: 410, y1: 540 } : { x0: 76, x1: 182, y0: 540, y1: 650 };
const preview = two ? { x0: 800, x1: 1430, y0: 140, y1: 760 } : { x0: 1000, x1: 1420, y0: 200, y1: 455 };

async function analyse(page, mode) {
  const png = (await page.screenshot()).toString("base64");
  return page.evaluate(async ({ png, mode, region, preview, two }) => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height), context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = context.getImageData(0, 0, image.width, image.height).data;
    const at = (x, y) => { const i = (y * image.width + x) * 4; return [data[i], data[i + 1], data[i + 2]]; };
    if (mode === "track") {
      const lit = (x, y) => { const [r, g, b] = at(x, y); return r + g + b > 340; };
      for (let y = region.y0; y < region.y1; y++) for (let x = region.x0; x < region.x1 - 7; x++) {
        let solid = true;
        for (let c = x; c < x + 7 && solid; c++) for (let d = y; d < y + 8 && solid; d++) solid = lit(c, d);
        if (solid) return { y: y + 4, knob: x + 4 };
      }
      return null;
    }
    const w = preview.x1 - preview.x0, h = preview.y1 - preview.y0, mask = new Uint8Array(w * h);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const [r, g, b] = at(x + preview.x0, y + preview.y0);
      mask[y * w + x] = two ? (r + g + b < 62 || (Math.abs(r - 128) < 10 && Math.abs(g - 128) < 10 && Math.abs(b - 128) < 10) ? 1 : 0) : (r > 75 && r < 200 && Math.abs(r - g) < 14 && Math.abs(g - b) < 14 ? 1 : 0);
    }
    let best = null;
    for (let i = 0; i < mask.length; i++) {
      if (!mask[i]) continue;
      mask[i] = 0;
      const stack = [i]; let n = 0, x0 = w, x1 = 0, y0 = h, y1 = 0;
      while (stack.length) {
        const k = stack.pop(), x = k % w, y = (k / w) | 0; n++;
        x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y);
        for (const next of [x > 0 ? k - 1 : -1, x < w - 1 ? k + 1 : -1, k - w, k + w]) if (next >= 0 && next < mask.length && mask[next]) { mask[next] = 0; stack.push(next); }
      }
      if (!best || n > best.n) best = { n, width: x1 - x0 + 1, height: y1 - y0 + 1 };
    }
    return best;
  }, { png, mode, region, preview, two });
}

const read = async (page) => {
  const text = await page.evaluate(() => document.body.innerText + "\n" + [...document.querySelectorAll("[aria-label]")].map((e) => e.getAttribute("aria-label")).join("\n"));
  const value = text.match(new RegExp(label + ", slider, value ([0-9.]+)"));
  const vector = text.match(/extrude@vector[^\[(]*[\[(]0, 0, ([0-9.]+)[\])]/);
  const notices = [...new Set(text.match(/could not be computed[^\n]*|operation was refused \([^)]*\)|A tool run is still active|failed to load[^\n]*|could not be downloaded/g) ?? [])];
  return { value: value ? Number(value[1]) : null, vector: vector ? Number(vector[1]) : null, computing: /Computing \d/.test(text), notices };
};

for (let run = Number(process.env.FIRST_RUN ?? 1); run < Number(process.env.FIRST_RUN ?? 1) + Number(runs); run++) {
  const started = Date.now(), seconds = () => (Date.now() - started) / 1000;
  const context = await chromium.launchPersistentContext("", { headless: true, channel: "chromium", args: ["--js-flags=--max-old-space-size=1024", "--enable-unsafe-webgpu", "--use-angle=metal"], viewport: { width: 1440, height: 900 }, colorScheme: "dark", locale: "en-US" });
  const page = context.pages()[0] ?? (await context.newPage());
  const faults = [];
  await page.addInitScript(() => {
    window.__busy = 0;
    const has = (value, depth = 0) => {
      if (depth > 6 || value == null) return false;
      if (typeof value === "string") return value.includes("toolRun.busy");
      if (value instanceof ArrayBuffer) value = new Uint8Array(value);
      if (ArrayBuffer.isView(value)) return value.byteLength < 200000 && has(new TextDecoder().decode(value.slice()), depth);
      return typeof value === "object" && Object.values(value).some((entry) => has(entry, depth + 1));
    };
    for (const prototype of [Worker.prototype, MessagePort.prototype]) {
      const send = prototype.postMessage;
      prototype.postMessage = function (...args) {
        if (!this.__heard) { this.__heard = true; this.addEventListener("message", (event) => { if (has(event.data)) window.__busy++; }); }
        return send.apply(this, args);
      };
    }
  });
  page.on("console", (message) => { const text = message.text(); if (/toolRun\.busy|refused-turn effects|Flow host stopped|pageerror|extension fault|requester-retired|owner-not-current|guest of actor|worker fault|undeclared refusal|scheduled dispatch|overtaken|failed after its dispatch/.test(text)) faults.push(`${seconds().toFixed(1)} ${text.slice(0, 220)}`); });
  page.on("pageerror", (error) => faults.push(`${seconds().toFixed(1)} pageerror ${String(error).slice(0, 200)}`));
  const row = { editor, kind, run, faults };
  try {
    await page.goto(`http://127.0.0.1:6199/#/generation${editor}`, { timeout: 60000 });
    let track = null, state;
    const ready = async () => { state = await read(page); track = await analyse(page, "track"); return track && state.value !== null; };
    while (seconds() < 90 && !(await ready())) await page.waitForTimeout(500);
    if (kind !== "early") while (seconds() < 90) { state = await read(page); if (two ? !state.computing && (await analyse(page, "shape"))?.width > 100 : state.vector !== null) break; await page.waitForTimeout(1000); }
    if (kind !== "early") await page.waitForTimeout(3000);
    if (!track) { await page.screenshot({ path: `🗑️generated/graft/case-${editor}-${kind}-${run}.png` }); throw new Error("no slider knob found"); }
    row.before = { at: seconds(), ...(await read(page)), shape: await analyse(page, "shape") };
    const wheel = async (delta) => { await page.mouse.move(1115, 455); for (let i = 0; i < 4; i++) { await page.mouse.wheel(0, delta); await page.waitForTimeout(150); } await page.waitForTimeout(2500); return { shape: await analyse(page, "shape"), value: (await read(page)).value }; };
    const scale = (seen) => seen.shape ? Math.round((100 * seen.shape.width) / (seen.value + 1)) / 100 : null;
    if (kind === "wheel") { row.fittedScale = scale({ shape: row.before.shape, value: row.before.value }); row.wheelScale = scale(await wheel(120)); }
    let seed = run * 7919 + (two ? 1 : 2) + kind.length;
    const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
    const count = kind === "rapid" ? 10 : 1;
    let moved = 0, previous = row.before.value;
    for (let i = 0; i < count; i++) {
      track = (await analyse(page, "track")) ?? track;
      const span = two ? [103, 134] : [92, 165];
      let target = Math.round(span[0] + random() * (span[1] - span[0]));
      if (i === count - 1) target = two ? (run % 2 ? 128 : 104) : (run % 2 ? 108 : 160);
      const from = track.knob ?? (two ? 110 : 128);
      (row.tracks ??= []).push([track.y, from, target]);
      await page.mouse.move(from, track.y); await page.mouse.down(); await page.mouse.move(target, track.y, { steps: 5 }); await page.mouse.up();
      moved++;
      if (kind === "rapid") await page.waitForTimeout(250);
    }
    const dragged = seconds();
    await page.waitForTimeout(4000);
    const matches = async () => {
      state = await read(page);
      const shape = await analyse(page, "shape");
      const drawn = two ? !!shape && shape.height > 4 && Math.abs((shape.width / shape.height) * 11 - 1 - state.value) <= Math.max(2.5, state.value * 0.12) : state.vector === state.value;
      return { drawn: drawn && state.value !== previous, ok: drawn && state.value !== previous && state.notices.filter((n) => !/command-unmeasurable/.test(n)).length === 0 && (!two || !state.computing), shape, state };
    };
    let result = await matches();
    while (seconds() - dragged < 40 && !result.ok) { await page.waitForTimeout(3000); result = await matches(); }
    await page.waitForTimeout(6000);
    result = await matches();
    row.drags = moved; row.last = result.state.value; row.changed = result.state.value !== previous; row.settled = seconds() - dragged;
    if (kind === "wheel") row.afterScale = scale({ shape: result.shape, value: result.state.value });
    if (kind === "fitbutton") {
      row.drawnBeforeFit = result.drawn;
      const small = await wheel(200); row.wheeledWidth = small.shape?.width ?? null;
      const button = page.getByRole("button", { name: "Zoom to fit" }).last(), box = await button.boundingBox();
      row.button = box && [Math.round(box.x + box.width / 2), Math.round(box.y + box.height / 2)];
      await button.click({ timeout: 10000 }); await page.waitForTimeout(3000);
      row.fittedWidth = (await analyse(page, "shape"))?.width ?? null;
    }
    row.busy = await page.evaluate(() => window.__busy);
    row.after = { at: seconds(), ok: result.ok && row.changed, drawn: result.drawn, shape: result.shape, ...result.state };
    await page.screenshot({ path: out.replace(/\.jsonl$/, `-${run}.png`) });
  } catch (error) {
    row.error = String(error).slice(0, 300);
  } finally {
    await context.close();
  }
  appendFileSync(out, `${JSON.stringify(row)}\n`);
  console.log(JSON.stringify({ fittedScale: row.fittedScale, wheelScale: row.wheelScale, afterScale: row.afterScale, wheeledWidth: row.wheeledWidth, button: row.button, fittedWidth: row.fittedWidth, run, busy: row.busy, value: row.last, changed: row.changed, ok: row.after?.ok, drawn: row.after?.drawn, shape: row.after?.shape, vector: row.after?.vector, before: row.before?.shape, notices: row.after?.notices, faults: row.faults.length, error: row.error, tracks: row.tracks?.slice(0, 2) }));
}
