import { open, sleep, S } from "./lp-run.mjs";
const only = (process.argv[2] ?? "").split(",");
const s = await open("act", "/Users/ueli/.sbc/saved-sessions/edits150-v6");
const { page } = s;
const shape = "cad-play-shape";
const picture = "[data-semio-last-picture]";
const camera = (of) => page.evaluate(([id, pictured]) => { const h = [...document.querySelectorAll(".semio-world-3d-host")].find((h) => h.dataset.windowInstanceId === id && Boolean(h.closest("[data-semio-last-picture]")) === pictured); const c = JSON.parse(h?.dataset.viewportCameraJson ?? "null"); return c && JSON.stringify([c.position, c.target].map((p) => p.map((v) => Math.round(v * 100) / 100))); }, [shape, of]);
const shows = () => page.waitForSelector(`${picture} .semio-world-3d-host[data-instances-json]`, { timeout: 20000 }).then(() => true, () => false);
const noted = () => page.evaluate(() => document.querySelector("[data-semio-last-picture-notice]")?.textContent ?? "(no picture)");
const banner = () => page.evaluate(() => document.querySelector("[data-semio-last-picture] progress")?.parentElement.innerText.replace(/\n/g, " | ") ?? "(no picture)");
const pictured = () => page.evaluate(() => Boolean(document.querySelector("[data-semio-last-picture]")));
const record = (change) => page.evaluate((change) => new Promise((done) => { const o = indexedDB.open("semio-pictures"); o.onsuccess = () => { const store = o.result.transaction("pictures", "readwrite").objectStore("pictures"); const q = store.getAll(); q.onsuccess = () => { const r = q.result[0]; store.put({ ...r, ...change }); done(r.digest.slice(0, 8)); }; }; }), change);
const reopen = async () => { await page.goto("about:blank"); await page.goto(s.url); };
const say = (...words) => console.log(...words);
const run = (name) => !only[0] || only.includes(name);
await page.goto(s.url); await s.loaded(100); say("kept", JSON.stringify((await s.kept()).r));
await sleep(2000);
if (run("use")) {
  await reopen(); say("picture", await shows()); await sleep(1500);
  const before = await camera(true);
  await page.mouse.move(450, 260); await page.mouse.down(); await page.mouse.move(540, 300, { steps: 8 }); await page.mouse.up(); await sleep(500);
  const orbited = await camera(true);
  say("orbit moved the picture camera:", before !== orbited, "| drag said:", JSON.stringify(await noted()));
  await page.mouse.move(350, 250); await page.mouse.wheel(0, -200); await sleep(700);
  const zoomed = await camera(true);
  say("wheel zoomed:", zoomed !== orbited, zoomed);
  await page.mouse.click(200, 250); await sleep(200); say("click said:", JSON.stringify(await noted()));
  await sleep(4500); say("notice gone:", JSON.stringify(await noted()));
  await page.keyboard.press("Shift+B"); await sleep(200); say("Shift+B said:", JSON.stringify(await noted()));
  await sleep(4500); await page.keyboard.press("Delete"); await sleep(200); say("Delete said:", JSON.stringify(await noted()));
  await page.screenshot({ path: `${S}/lp-act-notice.png` });
  say("banner:", await banner());
  const left = zoomed;
  await s.loaded(100); await sleep(2000);
  const real = await camera(false);
  say("camera after handover is the one left in the picture:", real === left, left, real);
  await reopen(); await s.loaded(100); await sleep(2000);
  say("camera after another opening:", (await camera(false)) === left);
}
for (const [name, after] of [["stop-early", 1000], ["stop-late", 5000]]) {
  if (!run(name)) continue;
  await reopen(); say(name, "picture", await shows()); await sleep(after);
  say(" at the stop: picture", await pictured(), await banner());
  let loads = 0; const count = () => loads++; page.on("load", count);
  await Promise.all(page.workers().filter((w) => w.url().includes("shard-worker")).map((w) => w.evaluate(() => { setTimeout(() => { throw new Error("test stop of the guest"); }, 0); }).catch(() => {})));
  await sleep(2500);
  say(" after the stop: reloaded by itself", loads > 0, "picture again", await shows());
  await s.loaded(100).then(async () => say(" opened whole", JSON.stringify(await s.real())), async () => say(" NOT opened", await page.evaluate(() => document.body.innerText.slice(0, 300))));
  page.off("load", count);
  await page.evaluate(() => sessionStorage.clear()); await sleep(1500);
}
if (run("refused")) {
  await s.kept(); await sleep(8000);
  const digest = await record({ page: "https://old/assets/page.js" });
  await reopen(); await sleep(2500); say("record of an older page version: picture", await pictured()); await s.loaded(100); await sleep(9000);
  const again = await record({});
  say("written again for this version:", again === digest);
  await record({ digest: "0".repeat(64) });
  await reopen(); await sleep(2500); say("record of other bytes: picture", await pictured()); await s.loaded(100); await sleep(9000);
}
if (run("new")) {
  await page.getByText("New document", { exact: true }).click(); await sleep(1500);
  say("new document: picture", await pictured());
  await s.loaded(5); await sleep(2000); say("objects", JSON.stringify(await s.real()));
  await sleep(8000);
  await reopen(); say("next opening shows a picture of the new document:", await shows(), JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[data-semio-last-picture] .semio-world-3d-host")].map((h) => JSON.parse(h.dataset.instancesJson).length))));
  await s.loaded(5); await sleep(8000);
  say("records", JSON.stringify(await s.records()));
  await page.locator("[data-semio-browser-document-action=list]").click(); await sleep(500);
  const current = page.locator("[data-semio-browser-document][aria-current=true]");
  await current.locator("[data-semio-browser-document-action=delete]").click(); await sleep(500);
  await page.locator("[data-semio-browser-document-action=confirm-delete]").click(); await sleep(400);
  say("after delete of the open document: picture", await pictured());
  await sleep(6000); say("records after delete", JSON.stringify(await s.records()));
}
say("errors:", JSON.stringify([...new Set(s.logs.filter((l) => /pageerror|last picture/.test(l)))].slice(0, 6)));
await s.context.close();
