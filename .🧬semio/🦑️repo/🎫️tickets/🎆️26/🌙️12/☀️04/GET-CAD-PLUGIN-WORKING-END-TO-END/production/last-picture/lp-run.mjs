import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { execSync } from "node:child_process";
export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
export const S = "/private/tmp/claude-501/s/558858879920/scratchpad";
export const args = ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"];
export const origin = "127.0.0.1:8793";
export const server = process.env.SERVER ?? "127.0.0.1:8811";
export async function open(name, profile, locale) {
  const dir = `${S}/lp-${name}`;
  execSync(`rm -rf '${dir}'`);
  if (profile) execSync(`cp -cR '${profile}' '${dir}'; rm -rf '${dir}/Default/Cache' '${dir}/Default/Code Cache' '${dir}'/Singleton*`);
  const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, ...(locale ? { locale } : {}), viewport: { width: 1400, height: 900 }, args: [...args, `--host-resolver-rules=MAP ${origin} ${server}`] });
  const page = context.pages()[0] ?? (await context.newPage());
  const logs = [];
  page.on("console", (m) => { if (m.type() === "error" || m.type() === "warning") logs.push(m.text().slice(0, 300)); });
  page.on("pageerror", (e) => logs.push("pageerror " + e.message));
  await page.addInitScript(() => {
    const log = (window.__t = []);
    let last = "";
    const count = (host) => JSON.parse(host?.dataset.instancesJson ?? "[]").length;
    setInterval(() => {
      const picture = document.querySelector("[data-semio-last-picture]");
      const shown = picture ? [...picture.querySelectorAll(".semio-world-3d-host")].map(count) : null;
      const real = [...document.querySelectorAll(".semio-world-3d-host")].filter((h) => !h.closest("[data-semio-last-picture]")).map(count);
      const gate = document.querySelector("[data-semio-document-opening]")?.getAttribute("data-semio-document-opening") ?? null;
      const what = JSON.stringify({ shown, real, gate, text: picture?.querySelector("p")?.textContent ?? null, canvases: document.querySelectorAll("canvas").length });
      if (what !== last) { last = what; log.push([Math.round(performance.now()), what]); }
    }, 25);
  });
  const url = `http://${origin}/`;
  const records = () => page.evaluate(() => new Promise((done) => { const o = indexedDB.open("semio-pictures"); o.onupgradeneeded = () => o.result.createObjectStore("pictures", { keyPath: "key" }); o.onsuccess = () => { const q = o.result.transaction("pictures").objectStore("pictures").getAll(); q.onsuccess = () => { done(q.result.map((r) => ({ bytes: r.bytes, digest: r.digest.slice(0, 8), page: r.page.split("/").slice(-3).join("/") }))); o.result.close(); }; }; }));
  const real = () => page.evaluate(() => [...document.querySelectorAll(".semio-world-3d-host")].filter((h) => !h.closest("[data-semio-last-picture]")).map((h) => JSON.parse(h.dataset.instancesJson ?? "[]").length));
  const loaded = async (atLeast = 1) => page.waitForFunction((n) => !document.querySelector("[data-semio-document-opening]") && !document.querySelector("[data-semio-last-picture]") && [...document.querySelectorAll(".semio-world-3d-host")].some((h) => JSON.parse(h.dataset.instancesJson ?? "[]").length >= n), atLeast, { timeout: 200000, polling: 250 });
  const kept = async (timeout = 60000) => { const from = Date.now(); for (;;) { const r = await records(); if (r.length) return { r, ms: Date.now() - from }; if (Date.now() - from > timeout) return { r, ms: -1 }; await sleep(500); } };
  return { context, page, url, logs, records, real, loaded, kept, dir };
}
export const summary = (log) => {
  const parsed = log.map(([t, w]) => [t, JSON.parse(w)]);
  const full = parsed.find(([, w]) => w.shown && w.shown.length && w.shown.some((n) => n > 0));
  const gone = full ? parsed.find(([t, w]) => t > full[0] && w.shown === null) : null;
  const max = Math.max(...parsed.flatMap(([, w]) => w.real), 0);
  const realAt = parsed.find(([, w]) => w.real.includes(max))?.[0];
  return { pictureMs: full?.[0], pictureWindows: full?.[1].shown, handoverMs: gone?.[0], realMs: realAt, realCount: max, texts: [...new Set(parsed.map(([, w]) => w.text).filter(Boolean))].slice(0, 12) };
};
