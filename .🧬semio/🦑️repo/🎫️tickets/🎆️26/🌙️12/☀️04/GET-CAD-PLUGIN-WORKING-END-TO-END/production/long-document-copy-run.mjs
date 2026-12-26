/** 💼️ The full JSON copy of a long document: does a file come, how large and how long, what is said; then into an emptied document: every object, name, layer and
 * material, and one undo. usage: long-document-copy-run.mjs <url>   CASES=failing,history,drawn
 * failing = a copy of the saved 500-object profile; history = 10 boxes and undo/redo up to 700 steps; drawn = that profile drawn on to 700 boxes. */
import { execFileSync } from "node:child_process";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { anchorDrawing } from "./drawn-points.mjs";
import { compare, parts } from "./full-copy-compare.mjs";

const url = process.argv[2], server = new URL(url).host, sleep = ms => new Promise(r => setTimeout(r, ms));
const shape = "#cad-play-shape .semio-world-3d-host", flags = ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"];
async function opened(dir, origin) {
  const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, acceptDownloads: true, args: [...flags, ...(origin ? [`--host-resolver-rules=MAP ${origin} ${server}`] : [])] });
  const page = anchorDrawing(await context.newPage()), logs = [];
  page.on("console", m => { if (["error", "warning"].includes(m.type())) logs.push(m.text().slice(0, 500)); });
  const s = { context, page, logs };
  s.count = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, shape).catch(() => -1);
  s.until = async (ok, ms) => { for (const t = Date.now(); Date.now() - t < ms; await sleep(150)) if (ok(await s.count())) return true; return false; };
  s.watch = () => page.evaluate(() => { window.__said = []; new MutationObserver(() => { for (const node of document.querySelectorAll("[role=alert],[role=status]")) { const said = (node.innerText ?? "").replace(/\s+/g, " ").replace(/(Close|Schließen)$/, "").trim(); if (said && !/^(Saved in this browser\.|local only|Undo|Redo)$|Step: Ready|Matches:|selected/.test(said) && !window.__said.includes(said)) window.__said.push(said.slice(0, 400)); } }).observe(document.body, { subtree: true, childList: true, characterData: true }); });
  s.said = () => page.evaluate(() => (window.__said ?? []).splice(0).map(t => `«${t}»`).join(" ")).catch(() => "?");
  s.load = async (address, n = 1) => { await page.goto(address); await page.waitForSelector(`${shape}[data-instances-json]`, { timeout: 300000 }); await s.until(c => c >= n, 240000); await sleep(5000); await s.watch(); await page.mouse.click(680, 250); await sleep(600); };
  s.box = async k => { await page.keyboard.press("Shift+B"); await sleep(350); const x = 60 + (k * 37) % 170, y = 310 + (k % 3) * 12; for (const [a, b] of [[x, y], [x + 55, y + 22], [x + 55, y - 40]]) { await page.mouse.click(a, b); await sleep(250); } };
  const actions = async () => { const search = page.locator("#cad-play-shape").getByPlaceholder("Search entries"); if (!await search.isVisible().catch(() => false)) await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click(); await search.fill("port"); await sleep(600); };
  s.export = async () => {
    await actions(); const t0 = Date.now(), waiting = page.waitForEvent("download", { timeout: 240000 }).catch(() => null);
    await page.getByRole("button", { name: /^Export JSON/ }).click();
    const got = await waiting, ms = Date.now() - t0;
    return got ? { buffer: readFileSync(await got.path()), name: got.suggestedFilename(), ms } : { buffer: null, ms };
  };
  s.import = async buffer => { await actions(); const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), page.getByRole("button", { name: "Import CAD File" }).click()]); await chooser.setFiles({ name: "copy.json", mimeType: "application/json", buffer }); };
  return s;
}
const profile = async name => {
  const dir = `${tmpdir()}/long-${name}-${new URL(url).port}`;
  rmSync(dir, { recursive: true, force: true });
  if (name === "history") return { dir };
  execFileSync("cp", ["-cR", `${process.env.HOME}/.sbc/saved-sessions/edits500-fails`, dir]);
  for (const gone of ["Default/Cache", "Default/Code Cache", "SingletonLock", "SingletonCookie", "SingletonSocket"]) rmSync(`${dir}/${gone}`, { recursive: true, force: true });
  return { dir, origin: "127.0.0.1:8793" };
};
const build = {
  failing: async (s, address) => { await s.load(address, 500); return "the saved document"; },
  history: async (s, address) => {
    await s.load(address);
    let steps = 0, lost = 0;
    for (let i = 0; i < 10; i++) { const n = await s.count(); await s.box(i); if (await s.until(c => c === n + 1, 9000)) steps++; }
    const reopen = async () => { await sleep(4000); const n = await s.count(); await s.load(address, n); };
    for (let session = 0; steps < 700; ) {
      const n = await s.count();
      for (const [chord, to] of [["Meta+z", n - 1], ["Meta+Shift+z", n]]) {
        await s.page.keyboard.press(chord);
        if (await s.until(c => c === to, 6000)) { steps++; session++; } else { lost++; await reopen(); session = 0; break; }
      }
      if (session >= 110) { await reopen(); session = 0; }
      if (lost > 40) break;
    }
    return `${steps} steps (${lost} keys without effect, reopened)`;
  },
  drawn: async (s, address) => {
    await s.load(address, 500);
    let k = 0;
    while (await s.count() < 700 && k < 320) { const n = await s.count(); await s.box(k++); await s.until(c => c === n + 1, 9000); }
    return `${await s.count()} drawn objects`;
  },
};
for (const name of (process.env.CASES ?? "failing,history,drawn").split(",")) {
  const { dir, origin } = await profile(name), address = origin ? `http://${origin}/` : url;
  let s;
  try {
    s = await opened(dir, origin);
    const made = await build[name](s, address);
    await sleep(5000);
    const objects = await s.count(); await s.said();
    const file = await s.export();
    await sleep(4000);
    const told = await s.said();
    console.log(`${name}: ${made}, ${objects} objects drawn | export: ${file.buffer ? `${file.name}, ${file.buffer.length} B after ${(file.ms / 1000).toFixed(1)} s` : `NO FILE after ${(file.ms / 1000).toFixed(0)} s`} | said: ${told || "nothing"}`);
    if (!file.buffer) { console.log(`   console: ${s.logs.slice(-3).join(" ; ").slice(0, 600)}`); continue; }
    writeFileSync(`${tmpdir()}/long-${name}.json`, file.buffer);
    const fresh = await opened(`${dir}-into`, null);
    try {
      await fresh.load(url);
      await fresh.page.keyboard.press("Meta+a"); await sleep(1000); await fresh.page.keyboard.press("Delete"); await fresh.until(c => c === 0, 20000); await sleep(3000);
      const empty = (await fresh.export()).buffer; await fresh.said();
      await fresh.import(file.buffer);
      const t0 = Date.now(); let notices = "";
      while (Date.now() - t0 < 300000 && await fresh.count() < objects && !/Nothing was changed|could not|not /i.test(notices)) { await sleep(2000); notices += await fresh.said(); }
      await sleep(8000); notices += await fresh.said();
      const got = await fresh.count();
      console.log(`   import into an emptied document: ${got} of ${objects} objects after ${((Date.now() - t0) / 1000).toFixed(0)} s | said: ${notices.slice(0, 500) || "nothing"}`);
      if (got > 0) {
        const again = (await fresh.export()).buffer;
        if (again) console.log(`   ${compare(file.buffer, empty, again).split("\n").map(line => line.split("\n")[0]).filter(line => /^[a-z]/.test(line)).join("; ")}`);
        await fresh.page.mouse.click(680, 250); await sleep(500); await fresh.page.keyboard.press("Meta+z");
        console.log(`   one undo after the import: ${await fresh.until(c => c === 0, 30000) ? "back to the empty document" : `FAILS, ${await fresh.count()} objects`}`);
      }
    } finally { await fresh.context.close(); rmSync(`${dir}-into`, { recursive: true, force: true }); }
  } catch (error) {
    console.log(`${name}: NOT POSSIBLE: ${error.message.split("\n")[0].slice(0, 200)} | ${s?.logs.slice(-2).join(" ; ").slice(0, 400)}`);
  } finally { await s?.context.close().catch(() => {}); rmSync(dir, { recursive: true, force: true }); }
}
