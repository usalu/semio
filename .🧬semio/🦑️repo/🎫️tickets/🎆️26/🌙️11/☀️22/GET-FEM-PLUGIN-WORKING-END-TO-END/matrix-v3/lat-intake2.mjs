import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/lat/", import.meta.url));
const app = { ...APPS[process.env.LAT_APP ?? "3d"] };
const base = `http://127.0.0.1:${app.port ?? (process.env.LAT_APP === "2d" ? 6086 : 6087)}`;
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init();
const tag = process.argv[2] ?? "intake";
try {
  console.log("boot", await x.boot(150000));
  await x.toSummary();
  await x.page.waitForTimeout(1500);
  const installed = await x.page.evaluate(async (base) => {
    const url = base + "/@fs/C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/📥️intake/🟦️.ts";
    const m = await import(/* @vite-ignore */ url);
    const W = new WeakMap(); const P = m.OwnedUiPatchIntake.prototype; const adv = P.advance; const T = globalThis.__intake = { patches: [], cur: null };
    P.advance = function (g) {
      const t0 = performance.now(); const r = adv.call(this, g); const dt = performance.now() - t0;
      let c = W.get(this); if (!c) { c = { start: t0, steps: 0, ms: 0, bytes: 0, ph: {} }; W.set(this, c); T.patches.push(c); }
      c.steps++; c.ms += dt; c.bytes += r.bytes ?? 0; const p = (c.ph[r.phase] ??= [0, 0, 0]); p[0]++; p[1] += dt; p[2] += r.bytes ?? 0; c.end = t0 + dt;
      return r;
    };
    const b = await import(base + "/@fs/C:/semio/🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/🎬️scene/🔗️binding/🟦️.ts");
    const BW = new WeakMap(); const BP = b.OwnedUiSceneBindingCursor.prototype; const badv = BP.advance; T.bind = [];
    BP.advance = function (g) { const t0 = performance.now(); const r = badv.call(this, g); const dt = performance.now() - t0; let c = BW.get(this); if (!c) { c = { steps: 0, ms: 0, ph: {} }; BW.set(this, c); T.bind.push(c); } c.steps++; c.ms += dt; const p = (c.ph[r.phase] ??= [0, 0]); p[0]++; p[1] += dt; return r; };
    return Object.keys(m).concat(Object.keys(b));
  }, base);
  console.log("wrapped", installed);
  await x.hover(...app.nodeA.at, 1200);
  await x.page.evaluate(() => { __intake.patches.length = 0; __intake.bind.length = 0; });
  await x.page.mouse.down(); await x.page.mouse.up();
  await x.page.waitForTimeout(5000);
  const bind = await x.page.evaluate(() => __intake.bind.map(c => ({ steps: c.steps, ms: +c.ms.toFixed(2), ph: Object.fromEntries(Object.entries(c.ph).map(([k, v]) => [k, [v[0], +v[1].toFixed(2)]])) })));
  writeFileSync(`${out}${tag}-bind.json`, JSON.stringify(bind));
  const res = await x.page.evaluate(() => __intake.patches.map(c => ({ steps: c.steps, ms: +c.ms.toFixed(1), bytes: c.bytes, span: +(c.end - c.start).toFixed(1), ph: Object.fromEntries(Object.entries(c.ph).map(([k, v]) => [k, [v[0], +v[1].toFixed(1), v[2]]])) })));
  writeFileSync(`${out}${tag}.json`, JSON.stringify(res, null, 1));
  console.log(JSON.stringify(res.map(r => ({ steps: r.steps, ms: r.ms, span: r.span, bytes: r.bytes }))));
} catch (e) { console.log("ERR", e.stack.slice(0, 400)); } finally { await browser.close(); }
