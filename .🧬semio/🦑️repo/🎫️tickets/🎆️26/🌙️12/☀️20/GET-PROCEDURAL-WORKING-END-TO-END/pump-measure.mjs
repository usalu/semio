/** ⛽️ One fresh-profile boot measuring main-thread posts per second and browser CPU while idle and after a 2D slider drag, time from drag to drawing, and the flow pumps while pending: `pump-measure.mjs <out.jsonl> <2d|3d> <label>`; serve on 127.0.0.1:6199. */
import { execFileSync } from "node:child_process";
import { appendFileSync } from "node:fs";
import { base, open, settle } from "./matrix-browser.mjs";
const [out, editor, label] = process.argv.slice(2);

const cpu = () => {
  const rows = execFileSync("ps", ["-axo", "pid=,ppid=,time=,command="], { maxBuffer: 1 << 26 }).toString().split("\n").map((l) => /^\s*(\d+)\s+(\d+)\s+([\d:.]+)\s+(.*)$/.exec(l)).filter(Boolean);
  const mine = new Set(rows.filter((r) => Number(r[2]) === process.pid && /chrom/i.test(r[4])).map((r) => r[1]));
  for (let grown = true; grown; ) { grown = false; for (const r of rows) if (mine.has(r[2]) && !mine.has(r[1])) { mine.add(r[1]); grown = true; } }
  return rows.filter((r) => mine.has(r[1])).reduce((sum, r) => sum + r[3].split(":").reduce((t, part) => t * 60 + Number(part), 0), 0);
};
const { context, page, errors } = await open();
await page.addInitScript(() => {
  window.__posts = 0;
  for (const prototype of [Worker.prototype, MessagePort.prototype]) {
    const send = prototype.postMessage;
    prototype.postMessage = function (...args) { window.__posts++; return send.apply(this, args); };
  }
});
const row = { label, editor, pumps: [] };
const sample = async () => ({ at: Date.now(), posts: await page.evaluate(() => window.__posts), cpu: cpu() });
const rate = (a, b) => { const s = (b.at - a.at) / 1000; return { seconds: Math.round(s), postsPerSecond: Math.round((b.posts - a.posts) / s), cpuCores: Math.round((100 * (b.cpu - a.cpu)) / s) / 100 }; };
const pumps = async (at) => row.pumps.push({ at, pumps: await page.evaluate(() => JSON.stringify([...(globalThis.__semioFlowPumps ?? [])].map((read) => read()), (_, v) => (typeof v === "bigint" ? `${v}n` : v instanceof Set ? [...v] : v instanceof Map ? [...v] : v))).catch((e) => String(e)) });
const drawing = async () => {
  const png = (await page.screenshot()).toString("base64");
  return page.evaluate(async (png) => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height), context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = context.getImageData(800, 140, 630, 620).data;
    let x0 = 630, x1 = -1, y0 = 620, y1 = -1;
    for (let i = 0; i < data.length; i += 4) {
      const [r, g, b] = [data[i], data[i + 1], data[i + 2]];
      if (r + g + b < 62 || (Math.abs(r - 128) < 10 && Math.abs(g - 128) < 10 && Math.abs(b - 128) < 10)) { const x = (i / 4) % 630, y = Math.floor(i / 4 / 630); x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
    }
    return x1 < 0 ? null : { width: x1 - x0 + 1, height: y1 - y0 + 1 };
  }, png);
};
try {
  await page.goto(`${base}#/generation${editor}`, { timeout: 60000 });
  await page.getByRole("combobox").first().waitFor({ timeout: 90000 });
  row.boot = (await settle(page, 30000)).settled;
  await page.waitForTimeout(5000);
  const idle = await sample();
  await page.waitForTimeout(10000);
  row.idle = rate(idle, await sample());
  await pumps("idle");
  if (editor === "2d") {
    const from = await sample();
    await page.mouse.move(110, 483); await page.mouse.down(); await page.mouse.move(128, 483, { steps: 5 }); await page.mouse.up();
    const dragged = Date.now();
    row.drawnAfter = null;
    const value = async () => Number(await page.evaluate(() => ((document.body.innerText + [...document.querySelectorAll("[aria-label]")].map((e) => e.getAttribute("aria-label")).join("\n")).match(/Width, slider, value ([0-9.]+)/) ?? [])[1]));
    row.value = await value();
    while (Date.now() - dragged < 30000) {
      const seen = await drawing();
      if (seen && seen.height > 4 && Math.abs((seen.width / seen.height) * 11 - 1 - row.value) <= Math.max(2.5, row.value * 0.12)) { row.drawnAfter = (Date.now() - dragged) / 1000; break; }
      if (row.pumps.length < 3 && Date.now() - dragged > (row.pumps.length === 1 ? 4000 : 20000)) await pumps(`${(Date.now() - dragged) / 1000}s after drag, not drawn`);
      await page.waitForTimeout(250);
    }
    row.drag = rate(from, await sample());
    const after = await sample();
    await page.waitForTimeout(8000);
    row.after = rate(after, await sample());
    await pumps("end");
  }
  row.pill = await page.evaluate(() => (document.body.innerText.match(/Computing[^\n]*/) ?? [null])[0]);
  await page.screenshot({ path: out.replace(/\.jsonl$/, `-${label}-${editor}.png`) });
} catch (error) {
  row.failure = String(error).slice(0, 300);
}
row.errors = errors.length;
await context.close();
appendFileSync(out, `${JSON.stringify(row)}\n`);
console.log(JSON.stringify({ ...row, pumps: row.pumps.length }));
