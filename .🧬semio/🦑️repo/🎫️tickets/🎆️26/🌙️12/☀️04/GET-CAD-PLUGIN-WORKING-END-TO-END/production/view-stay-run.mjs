/** 🎥️ LAW: the view of each window changes only when the person moves it: not by clicks, selection, tools, undo, panels or scene refreshes, and after a reload every window shows the view that was left, from the first frame with objects on. usage: view-stay-run.mjs <url> */
import { close, session, shape, sleep } from "./checks-lib.mjs";
const [url] = process.argv.slice(2);
const windows = ["#cad-play-shape", "#cad-play-building"];
const s = await session(url);
const { page } = s;
await s.context.addInitScript(() => {
  window.__first = {};
  new MutationObserver(() => {
    for (const host of document.querySelectorAll(".semio-world-3d-host")) {
      const id = host.closest("[id^=cad-play]")?.id;
      if (id && !window.__first[id] && JSON.parse(host.dataset.instancesJson ?? "[]").length && host.dataset.viewportCameraJson) window.__first[id] = host.dataset.viewportCameraJson;
    }
  }).observe(document, { subtree: true, childList: true, attributes: true });
});
const pose = json => { const c = JSON.parse(json ?? "{}"); return JSON.stringify([c.position, c.target].map(part => part?.map(v => Math.round(v * 100) / 100))); };
const views = async () => Object.fromEntries(await Promise.all(windows.map(async id => [id, pose(await page.locator(`${id} .semio-world-3d-host`).first().getAttribute("data-viewport-camera-json"))])));
let failed = 0;
const same = (step, was, is) => { const ok = windows.every(id => was[id] === is[id]); if (!ok) failed++; console.log(`${step}: ${ok ? "ok" : `FAIL ${JSON.stringify(was)} -> ${JSON.stringify(is)}`}`); };
await s.open();
const fresh = await views();
const drag = async (x, y) => { await page.mouse.move(x, y); await page.mouse.down(); await page.mouse.move(x + 90, y + 30, { steps: 8 }); await page.mouse.up(); await sleep(1500); };
await drag(450, 180);
await drag(450, 600);
const left = await views();
if (windows.some(id => left[id] === fresh[id])) { failed++; console.log("orbit: FAIL a drag did not move", JSON.stringify(left)); }
await s.box(95, 320); same("tool start, clicks and end", left, await views());
await page.mouse.click(300, 300); await sleep(1500); same("click and selection", left, await views());
await page.keyboard.press("Meta+z"); await sleep(1500); same("undo", left, await views());
await page.keyboard.press("Meta+Shift+z"); await sleep(1500); same("redo and scene refresh", left, await views());
for (const step of ["panel open or close", "panel again"]) { await page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }).click(); await sleep(1500); same(step, left, await views()); }
for (const round of ["reload", "second reload"]) {
  await s.reload();
  same(round, left, await views());
  const first = await page.evaluate(() => window.__first);
  same(`${round}, first frame with objects`, left, Object.fromEntries(windows.map(id => [id, pose(first[id.slice(1)])])));
  await page.mouse.click(300, 300); await sleep(1500); same(`${round}, first click`, left, await views());
}
await s.newDocument();
same("new document is fitted like a fresh start", fresh, await views());
console.log(failed ? `${failed} FAILED` : "all ok", [...new Set(s.logs.filter(line => /pageerror/.test(line)))].slice(0, 3).join(" | "));
await s.close(); await close();
process.exit(failed ? 1 : 0);
