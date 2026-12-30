/** ⏱️ Where the time of adding one picture goes as the note grows: every message between the page and its workers, with time
 * and size, for the pictures named in `SHOW`: `SEMIO_PROBE_URL=… node 🐍️archive-save-timing.mjs`. */
import { randomFillSync } from "node:crypto";
import { PNG } from "pngjs";
import { journey, deliver, blocks, clearNote, spot, until, ready } from "./🐍️journey-lib.mjs";

const count = Number(process.env.PICTURES ?? 24);
const shown = (process.env.SHOW ?? "1,11,23").split(",").map(Number);
const noise = (seed) => {
  const picture = new PNG({ width: 105, height: 105 });
  randomFillSync(picture.data);
  picture.data[0] = seed;
  return PNG.sync.write(picture).toString("base64");
};
const TAP = () => {
  window.__tap = [];
  const size = (value, depth = 0) => (value instanceof ArrayBuffer ? value.byteLength : ArrayBuffer.isView(value) ? value.byteLength : typeof value === "string" ? value.length : value && typeof value === "object" && depth < 4 ? Object.values(value).reduce((sum, entry) => sum + size(entry, depth + 1), 0) : 0);
  const Native = window.Worker;
  window.Worker = class extends Native {
    constructor(url, options) {
      super(url, options);
      const name = `${options?.name ?? ""} ${decodeURIComponent(String(url)).split("/").pop()}`.trim().slice(0, 40);
      this.__name = name;
      this.addEventListener("message", (event) => window.__tap.push([performance.now(), "in", name, size(event.data), String(event.data?.kind ?? event.data?.type ?? "")]));
    }
    postMessage(data, transfer) {
      window.__tap.push([performance.now(), "out", this.__name, size(data), String(data?.kind ?? data?.type ?? "")]);
      return super.postMessage(data, transfer);
    }
  };
};

await journey("archive-save-timing", async (page, { check }) => {
  await clearNote(page);
  for (let index = 0; index < count; index += 1) {
    const had = (await blocks(page)).length;
    const base64 = noise(index);
    const from = await page.evaluate(() => { window.__long ??= (() => { const long = []; new PerformanceObserver((list) => long.push(...list.getEntries().map((entry) => [entry.startTime, entry.duration]))).observe({ type: "longtask" }); return long; })(); window.__tap.length = 0; window.__long.length = 0; return performance.now(); });
    const started = Date.now();
    await deliver(page, "drop", { files: [{ name: `noise-${index}.png`, type: "image/png", base64 }] }, await spot(page, 0.1 + (index % 6) * 0.14, 0.15 + (Math.floor(index / 6) % 4) * 0.2));
    await until(page, (now) => now.length > had, 60000);
    const visible = Date.now() - started;
    await page.waitForTimeout(shown.includes(index) ? 6000 : 300);
    if (!shown.includes(index)) continue;
    const { tap, long } = await page.evaluate(() => ({ tap: window.__tap, long: window.__long }));
    console.log(`picture ${index}: visible after ${visible} ms; main-thread long tasks ${Math.round(long.reduce((sum, [, d]) => sum + d, 0))} ms; ${tap.length} messages`);
    const byWorker = {};
    for (const [, way, name, bytes] of tap) { const row = (byWorker[`${name} ${way}`] ??= [0, 0]); row[0] += 1; row[1] += bytes; }
    console.log(JSON.stringify(byWorker));
    let last = from;
    for (const [at, way, name, bytes, kind] of tap) {
      if (bytes > 20000 || at - last > 80) console.log(`  +${Math.round(at - from)} ms (gap ${Math.round(at - last)}) ${way} ${name} ${bytes} ${kind}`);
      last = at;
    }
  }
  check("pictures added", (await blocks(page)).length === count, (await blocks(page)).length);
}, { initScript: TAP });
