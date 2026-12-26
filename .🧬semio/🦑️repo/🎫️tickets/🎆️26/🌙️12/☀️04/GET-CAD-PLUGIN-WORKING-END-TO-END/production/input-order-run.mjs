/** usage: run.mjs <url> <perSpacing> <spacings,> [spherePerKind] */
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { anchorDrawing, drawnPoint } from "./drawn-points.mjs";
const [url, per = "50", spacings = "10,50,120,300", spheres = "10"] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
const page = anchorDrawing(await browser.newPage({ viewport: { width: 1400, height: 900 } }));
const logs = [];
page.on("console", m => { if (m.type() === "warning" || m.type() === "error") logs.push(m.text().slice(0, 200)); });
page.on("pageerror", e => logs.push("pageerror " + e.message));
await page.goto(url);
await page.waitForSelector("#cad-play-shape .semio-world-3d-host[data-instances-json]", { timeout: 90000 });
await page.waitForTimeout(4000);
const cdp = await page.context().newCDPSession(page);
let trials = 0;
const sleep = ms => new Promise(r => setTimeout(r, ms));
const state = async () => {
  const seen = await page.evaluate(() => { const h = document.querySelector("#cad-play-shape .semio-world-3d-host"); return h ? { n: JSON.parse(h.dataset.instancesJson ?? "[]").length, prompt: !!document.querySelector("#cad-play-shape [data-slot='window-tool-step']") } : null; });
  if (seen) return seen;
  await page.screenshot({ path: "/tmp/input-order-gone.png" });
  console.log("Shape window gone:", (await page.evaluate(() => document.body.innerText)).slice(0, 600), "after boxes " + trials + "\n" + [...new Set(logs)].slice(0, 8).join("\n"));
  process.exit(1);
};
const until = async (ok, ms) => { const t = Date.now(); for (;;) { const s = await state(); if (ok(s)) return { s, ms: Date.now() - t }; if (Date.now() - t > ms) return { s, ms: -1 }; await sleep(25); } };
const raw = (type, x, y, buttons) => cdp.send("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" ? "none" : "left", buttons, clickCount: type === "mouseMoved" ? 0 : 1 });
const press = async (x, y, mode) => {
  if (mode === "move") await raw("mouseMoved", x, y, 0);
  await raw("mousePressed", x, y, 1);
  await raw("mouseReleased", x, y, 0);
};
const settle = async (n0, label, stats) => {
  const added = await until(s => s.n === n0 + 1, 6000);
  if (added.ms < 0) {
    stats.lost.push(`${label} n=${added.s.n - n0} prompt=${added.s.prompt}`);
    for (let i = 0; i < 3; i++) await page.keyboard.press("Escape");
    await sleep(1500);
    return;
  }
  stats.commit = Math.max(stats.commit, added.ms);
  const gone = await until(s => !s.prompt && s.n === n0 + 1, 500);
  if (gone.ms >= 0) { stats.ok++; stats.max = Math.max(stats.max, gone.ms); }
  else stats.stale.push(`${label} prompt stayed; n=${gone.s.n - n0}`);
};
const undo = async (n0) => {
  await sleep(150);
  if ((await state()).n > n0) await page.keyboard.press("Meta+z");
  const back = await until(s => s.n === n0, 8000);
  if (back.ms < 0) console.log("undo did not restore", back.s.n, n0);
};
const trial = () => ({ ok: 0, max: 0, commit: 0, stale: [], lost: [] });
const report = (name, total, stats) => console.log(`${name}: ${stats.ok}/${total} exactly one more object and prompt gone <= 500 ms (slowest ${stats.max} ms; object after last release <= ${stats.commit} ms), prompt stayed ${stats.stale.length}, lost ${stats.lost.length}`, [...stats.stale, ...stats.lost].slice(0, 5).join("; "));
const box = await Promise.all([[90, 330], [190, 370], [190, 290]].map(([x, y]) => drawnPoint(page, x, y)));
for (const spacing of spacings.split(",").map(Number)) {
  const stats = trial();
  for (let i = 0; i < Number(per); i++) {
    await until(s => !s.prompt, 3000);
    const n0 = (await state()).n;
    trials++;
    await page.keyboard.press("Shift+B");
    for (const [x, y] of box) { await sleep(spacing); await press(x, y, i % 2 ? "nomove" : "move"); }
    await settle(n0, `#${i} ${i % 2 ? "nomove" : "move"}`, stats);
    await undo(n0);
  }
  report(`box spacing ${spacing} ms`, Number(per), stats);
}
for (const [name, rest, hover] of [["rest 1 s then click", 1000, true], ["rest 3 s then click", 3000, true], ["click 1 s later, no hover", 1000, false]]) {
  const stats = trial();
  for (let i = 0; i < Number(spheres); i++) {
    await until(s => !s.prompt, 3000);
    const n0 = (await state()).n;
    trials++;
    await page.keyboard.press("Shift+B");
    await sleep(1200);
    await press(...box[0], "move"); await sleep(800);
    await press(...box[1], "move"); await sleep(800);
    if (hover) await raw("mouseMoved", ...box[2], 0);
    await sleep(rest);
    await press(...box[2], "nomove");
    await settle(n0, `#${i}`, stats);
    await undo(n0);
  }
  report(`box height, ${name}`, Number(spheres), stats);
}
for (const [name, rest, hover, held] of [["sphere by search, rest 1 s", 1000, true], ["sphere by search, rest 3 s", 3000, true], ["sphere by search, no hover", 1000, false], ["sphere by search, rest 50 ms, button held 100 ms", 50, true, 100]]) {
  const stats = trial();
  for (let i = 0; i < Number(spheres); i++) {
    await until(s => !s.prompt, 3000);
    const n0 = (await state()).n;
    await page.locator("#cad-play-shape").getByText("Search", { exact: true }).click().catch(() => {});
    await sleep(400);
    await page.keyboard.type("sphere");
    await sleep(400);
    await page.keyboard.press("Enter");
    const started = await until(s => s.prompt, 4000);
    if (started.ms < 0) { console.log("sphere did not start", await page.evaluate(() => document.querySelector("#cad-play-shape").innerText.slice(0, 400))); break; }
    await sleep(300);
    await press(...box[0], "move"); await sleep(1000);
    if (hover) await raw("mouseMoved", ...box[1], 0);
    await sleep(rest);
    if (held) { await raw("mousePressed", ...box[1], 1); await sleep(held); await raw("mouseReleased", ...box[1], 0); } else await press(...box[1], "nomove");
    await settle(n0, `#${i}`, stats);
    await undo(n0);
  }
  report(name, Number(spheres), stats);
}
console.log("console warnings:", [...new Set(logs)].slice(0, 8).join("\n"));
await browser.close();
