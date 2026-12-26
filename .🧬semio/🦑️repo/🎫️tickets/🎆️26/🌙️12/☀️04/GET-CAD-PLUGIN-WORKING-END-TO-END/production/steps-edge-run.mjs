/** 🔢️ Many steps with few objects: boxes, then pairs of undo and redo, reopened at every mark. Shows from how many steps on a document no longer opens. usage: steps-edge-run.mjs <url> <boxes> <marks in steps, ascending> */
import { close, session, shape, sleep } from "./checks-lib.mjs";
const [url, boxes = "20", marks = "300,520,560,580,600,700"] = process.argv.slice(2);
const s = await session(url), { page } = s, said = [];
page.on("console", m => { if (["error", "warning"].includes(m.type())) said.push(m.text().slice(0, 900)); });
const count = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, shape);
const until = async (n, ms = 9000) => { for (const t = Date.now(); Date.now() - t < ms; await sleep(40)) if (await count() === n) return true; return false; };
await s.open(); let steps = 0;
for (let i = 0; i < Number(boxes); i++) { const n = await count(); await s.box(60 + (i * 37) % 170, 310 + (i % 3) * 12); if (await until(n + 1)) steps++; }
let lost = 0;
const reopen = async () => { await sleep(3500); const n = await count(); await page.reload(); for (const t = Date.now(); Date.now() - t < 120000 && await count() !== n; await sleep(200)); await sleep(2500); await page.mouse.click(680, 250); await sleep(300); };
for (const mark of marks.split(",").map(Number)) {
  await page.mouse.click(680, 250); await sleep(300); let dead = 0;
  while (steps < mark) {
    const n = await count(); await page.keyboard.press("Meta+z"); const undone = await until(n - 1, 4000);
    if (!undone) { lost++; if (++dead >= 3) { console.log(`   undo without effect three times at ${steps} steps; said: ${(await s.said()).replace(/Loading[^|]*\|?/g, "").slice(0, 200)}; console: ${said.slice(-2).join(" ; ").slice(0, 400)}; reloading`); await reopen(); dead = 0; if (lost > 60) break; } continue; }
    dead = 0; steps++; await page.keyboard.press("Meta+Shift+z"); if (await until(n, 4000)) steps++; else { lost++; console.log(`   redo without effect at ${steps} steps`); }
  }
  await sleep(4000); const n = await count(); said.length = 0; const t0 = Date.now(); await page.reload(); let result = "not in 120 s";
  for (; Date.now() - t0 < 120000; await sleep(250)) { if (/could not be opened completely|nicht vollst/.test(await page.evaluate(() => document.body.innerText))) { result = "NOT OPENED: " + said.filter(l => /document-load|stood still/i.test(l)).slice(-1).join("").slice(0, 600); break; } if (await count() === n) { result = "whole"; break; } }
  console.log(`${steps} steps, ${n} objects (${lost} keys without effect): ${result} after ${((Date.now() - t0) / 1000).toFixed(1)} s`); if (result !== "whole") break; await sleep(3000);
}
await close();
