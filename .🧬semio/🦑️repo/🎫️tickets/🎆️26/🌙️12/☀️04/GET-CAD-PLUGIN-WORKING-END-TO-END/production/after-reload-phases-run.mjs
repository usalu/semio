/** 🔁️ Every kind of commit again after a reload: box, sphere, difference, undo, redo, delete, import. usage: after-reload-phases-run.mjs <url> [per kind] [boxes before the reload] */
import { anchorDrawing } from "./drawn-points.mjs";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { fileURLToPath } from "node:url";
const [url, per = "20", before = "3"] = process.argv.slice(2);
const cube = fileURLToPath(new URL("./after-reload-cube.obj", import.meta.url));
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
const page = anchorDrawing(await browser.newPage({ viewport: { width: 1400, height: 900 } }));
const logs = [];
page.on("console", m => { if ((m.type() === "warning" || m.type() === "error") && !/^IO /.test(m.text())) logs.push(m.text().slice(0, 220)); });
page.on("pageerror", e => logs.push("pageerror " + e.message));
page.on("crash", () => console.log("PAGE CRASHED"));
browser.on("disconnected", () => console.log("BROWSER GONE", new Date().toISOString()));
const sleep = ms => new Promise(done => setTimeout(done, ms));
const shape = "#cad-play-shape .semio-world-3d-host";
const count = () => page.evaluate(sel => { const host = document.querySelector(sel); return host ? JSON.parse(host.dataset.instancesJson ?? "[]").length : -1; }, shape);
const reaches = async (wanted, ms = 6000) => { const start = Date.now(); for (;;) { if (await count() === wanted) return true; if (Date.now() - start > ms) return false; await sleep(30); } };
const click = async (x, y) => { await page.mouse.click(x, y); await sleep(350); };
const settle = async () => { for (let k = 0; k < 3; k++) await page.keyboard.press("Escape"); await sleep(300); };
const search = async word => { await page.locator("#cad-play-shape").getByText("Search", { exact: true }).click(); await sleep(300); await page.keyboard.type(word); await sleep(400); await page.keyboard.press("Enter"); await sleep(700); };
const box = async x => { await page.keyboard.press("Shift+B"); await sleep(400); for (const [a, b] of [[x, 340], [x + 80, 370], [x + 80, 300]]) await click(a, b); };
const history = async redo => { await page.keyboard.press(redo ? "Meta+Shift+z" : "Meta+z"); };
const notices = () => page.evaluate(() => [...document.querySelectorAll("[role=status],[role=alert]")].map(e => e.textContent).filter(Boolean).join(" | ").slice(0, 240));
const kinds = {
  box: { make: async () => box(60), delta: 1, steps: 1 },
  sphere: { make: async () => { await search("sphere"); await click(90, 330); await click(160, 350); }, delta: 1, steps: 1 },
  difference: { make: async n0 => { await box(60); await reaches(n0 + 1); await box(130); await reaches(n0 + 2); await sleep(600); await search("difference"); await click(80, 335); await sleep(500); await page.keyboard.press("Enter"); await sleep(900); await click(210, 355); await sleep(500); await page.keyboard.press("Enter"); }, delta: 1, steps: 3 },
  delete: { make: async n0 => { await box(60); await reaches(n0 + 1); await settle(); await sleep(600); await page.mouse.click(80, 335, { button: "right" }); await page.getByRole("menuitem", { name: /Delete Object/ }).click({ timeout: 4000 }); }, delta: 0, steps: 2 },
  import: { make: async () => { await page.getByText("File", { exact: true }).click(); await sleep(300); const chooser = page.waitForEvent("filechooser", { timeout: 5000 }); await page.getByRole("menuitem", { name: /Import CAD File/ }).click(); await (await chooser).setFiles(cube); }, delta: 1, steps: 1 },
};
const load = async () => { await page.waitForSelector(`${shape}[data-instances-json]`, { timeout: 120000 }); await sleep(6000); };
await page.goto(url);
await load();
for (let i = 0; i < Number(before); i++) { const n0 = await count(); await box(60 + i * 20); await reaches(n0 + 1); }
await sleep(3000);
const held = await count();
await page.reload();
await load();
console.log(`after reload: ${await count()} of ${held} objects`);
let failures = 0;
for (const [name, { make, delta, steps }] of Object.entries(kinds).filter(([name]) => (process.env.KINDS ?? Object.keys(kinds).join()).split(",").includes(name))) {
  const tally = { done: 0, undo: 0, redo: 0 }, seen = [];
  for (let i = 0; i < Number(per); i++) {
    await settle();
    const n0 = await count();
    try { await make(n0); } catch (error) { seen.push(`#${i} ${error.message.split("\n")[0]}`); continue; }
    if (await reaches(n0 + delta, 10000)) tally.done++; else { seen.push(`#${i} ${await count() - n0} instead of ${delta}; ${await notices()}`); await page.screenshot({ path: `${process.env.SHOT ?? "/tmp/after-reload"}-${name}.png` }); }
    const after = await count();
    await settle();
    await history(false);
    const undone = await page.waitForFunction(([sel, n]) => JSON.parse(document.querySelector(sel).dataset.instancesJson ?? "[]").length !== n, [shape, after], { timeout: 6000 }).then(() => true, () => false);
    if (undone) tally.undo++;
    await sleep(Number(process.env.GAP ?? 200));
    await history(true);
    if (undone && await reaches(after)) tally.redo++;
    await sleep(200);
    for (let k = 0; k < steps && await count() !== n0; k++) { await history(false); await sleep(700); }
    if (i === 2 && tally.done === 0) break;
  }
  failures += Number(per) - tally.done;
  console.log(`${name}: ${tally.done}/${per}, undo ${tally.undo}, redo ${tally.redo}`, seen.slice(0, 3).join("; "));
}
console.log("messages:", [...new Set(logs)].slice(0, 6).join(" | ") || "none");
await browser.close();
process.exit(failures ? 1 : 0);
