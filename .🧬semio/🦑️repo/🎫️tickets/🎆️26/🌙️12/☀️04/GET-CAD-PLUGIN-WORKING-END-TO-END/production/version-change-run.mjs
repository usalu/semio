/** 🔁 A document made on one version of the site, opened by the next one at the same address, in the same browser with its cache: everything is there, old and new steps can be undone.
 * usage: version-change-run.mjs <url> <served link> <old site> <new site> [boxes]; the server serves the link, which this run points at the old and then at the new site. */
import { rmSync, symlinkSync } from "node:fs";
import { close, session, shape, sleep } from "./checks-lib.mjs";

const [url, link, before, after, boxes = "25"] = process.argv.slice(2);
const serve = site => { rmSync(link, { force: true }); symlinkSync(site, link); };
serve(before);
const s = await session(url);
const { page } = s;
const state = () => page.evaluate(sel => { const list = JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]"); return { n: list.length, places: JSON.stringify(list.map(o => o.position ?? null)), app: [...document.scripts].map(e => e.src.split("/").pop()).filter(Boolean).join() }; }, shape);
const until = async (n, ms = 9000) => { for (const t = Date.now(); Date.now() - t < ms; await sleep(100)) if ((await state()).n === n) return true; return false; };
await s.open();
const first = (await state()).n;
let drawn = 0;
for (let i = 0; i < Number(boxes); i++) { const n = (await state()).n; await s.box(60 + (i * 37) % 170, 310 + (i % 3) * 12); if (await until(n + 1)) drawn++; else { await page.keyboard.press("Escape"); await page.keyboard.press("Escape"); } }
await sleep(4000);
const old = await state();
console.log(`old site: ${first} objects, ${drawn} drawn, ${old.n} in all, page ${old.app}`);
serve(after);
const t0 = Date.now(); await page.reload(); const back = await until(old.n, 90000); await sleep(3000);
const now = await state();
console.log(`new site: ${now.n} objects after ${Date.now() - t0 - 3000} ms, all back: ${back}, same places: ${now.places === old.places}, page changed: ${now.app !== old.app} (${now.app})`);
await page.mouse.click(700 - 20, 250); await sleep(500);
const key = async (chord, n, what) => { await page.keyboard.press(chord); console.log(what.padEnd(34), await until(n)); await sleep(700); };
await key("Meta+z", old.n - 1, "undo of an old step"); await key("Meta+z", old.n - 2, "undo of a second old step"); await key("Meta+Shift+z", old.n - 1, "redo"); await key("Meta+Shift+z", old.n, "redo");
let more = 0; for (let i = 0; i < 6; i++) { const n = (await state()).n; await s.box(60 + i * 30, 330); if (await until(n + 1)) more++; else { console.log("   not made: box", i, "at", 60 + i * 30, "| step:", (await s.step()).replace(/\s+/g, " ").slice(0, 120), "| said:", (await s.said()).replace(/Loading[^|]*\|?/g, "").slice(0, 160));  await page.keyboard.press("Escape"); await page.keyboard.press("Escape"); } }
console.log("drawn on the new site:", more, "of 6"); await sleep(3500);
const last = await state(); await page.reload(); console.log("reload on the new site, all back:", await until(last.n, 90000), last.n);
console.log("said:", JSON.stringify(await page.evaluate(() => window.__toasts)).slice(0, 500));
await close();
