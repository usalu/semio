/** 🐚️ Checks what surrounds the drawing: language, blocked storage, reload, two tabs, narrow windows, keyboard panels. Usage: node shell.mjs <origin> [screenshot folder] */
import { launchBrowser } from "./browser.mjs";
const [origin, shots] = process.argv.slice(2);
let failed = 0;
const check = (name, passed, seen = "") => { console.log(passed ? "ok  " : "FAIL", name, passed ? "" : JSON.stringify(seen)?.slice(0, 400)); if (!passed) failed++; };
const points = (...names) => JSON.stringify({ type: "FeatureCollection", features: names.map((name, index) => ({ type: "Feature", properties: { name }, geometry: { type: "Point", coordinates: [8 + index / 10, 47] } })) });
const drop = (page, name, text) => page.evaluate(([file, body]) => {
  const data = new DataTransfer(), canvas = [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0];
  data.items.add(new File([body], file));
  for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, dataTransfer: data, clientX: 640, clientY: 400 }));
}, [name, text]);
const text = (page) => page.evaluate(() => document.body.innerText);
const ready = async (page) => { await page.waitForFunction(() => document.querySelector("canvas") && !document.querySelector("[data-editor-cover]"), null, { timeout: 60000 }); await page.waitForTimeout(3000); };
const until = async (page, test, limit = 15000) => { let seen = ""; for (const end = Date.now() + limit; Date.now() < end; await page.waitForTimeout(150)) if (test(seen = await text(page))) return [true, seen]; return [false, seen]; };
const count = async (page, wanted) => { for (let turn = 0; turn < 6; turn++) { await page.keyboard.press("ControlOrMeta+a"); if ((await until(page, (now) => new RegExp(`\\b${wanted} features selected`).test(now), 2500))[0]) return true; } return false; };
const only = process.env.ONLY?.split(",");
const part = async (name, run) => {
  if (only && !only.includes(name)) return;
  const { context, close } = await launchBrowser();
  try { await run(context); } catch (error) { check(name, false, String(error)); } finally { await close(); }
};
await part("language", async (context) => {
  const page = await context.newPage();
  for (const [language, map, labels] of [
    ["Deutsch", /Karte/, [/\bAnsicht\b/, /\bBefehl\b/]],
    ["English", /\bMap\b/, [/\bView\b/, /\bCommand\b/]],
  ]) {
    await page.goto(`${origin}/`);
    const choice = page.getByRole("button", { name: language, exact: true });
    await choice.click();
    check(`${language}: the start page marks the language selected`, await choice.getAttribute("aria-pressed") === "true");
    await page.getByRole("link", { name: map }).click();
    await ready(page);
    const matches = (content) => labels.every((label) => label.test(content));
    check(`${language}: the start-page language reaches the app`, ...(await until(page, matches)));
    await page.reload();
    await ready(page);
    check(`${language}: the app keeps its language after reload`, ...(await until(page, matches)));
  }
});
await part("blocked", async (context) => {
  const page = await context.newPage();
  await page.addInitScript(() => { Object.defineProperty(globalThis, "indexedDB", { get: () => undefined }); for (const name of ["localStorage", "sessionStorage"]) Object.defineProperty(globalThis, name, { get: () => { throw new DOMException("denied", "SecurityError"); } }); });
  await page.goto(`${origin}/map/`);
  await ready(page);
  await page.keyboard.press("ControlOrMeta+a"); await page.waitForTimeout(800); await page.keyboard.press("Delete"); await page.waitForTimeout(3000);
  await drop(page, "two.geojson", points("A", "B"));
  check("without storage editing goes on", await count(page, 2), await text(page));
  check("without storage nothing is paused", !/Editing is paused/.test(await text(page)));
});
await part("tabs", async (context) => {
  const first = await context.newPage();
  await first.goto(`${origin}/map/`);
  await ready(first);
  await drop(first, "two.geojson", points("A", "B"));
  check("the first tab saves", ...(await until(first, (now) => now.includes("Saved in this browser"))));
  await first.evaluate(() => { sessionStorage.setItem("flash", ""); });
  await first.addInitScript(() => { const look = () => { if (/could not be opened/.test(document.body?.innerText ?? "")) globalThis.flashed = true; requestAnimationFrame(look); }; look(); });
  await first.reload();
  await ready(first);
  check("a reload tells no failure", !(await first.evaluate(() => globalThis.flashed === true)));
  const all = async (page) => { await page.bringToFront(); for (let turn = 0; turn < 8; turn++) { await page.keyboard.press("ControlOrMeta+a"); await page.waitForTimeout(1200); const found = /\b(\d+) features selected/.exec(await text(page)); if (found) return Number(found[1]); } return NaN; };
  const holds = async (page, wanted) => { for (let turn = 0; turn < 4; turn++) if (await all(page) === wanted) return true; return false; };
  const before = await all(first);
  const second = await context.newPage();
  await second.goto(`${origin}/map/`);
  await ready(second);
  await drop(second, "more.geojson", points("C", "D", "E"));
  check("the second tab shows its edit", await holds(second, before + 3), await text(second));
  await second.waitForTimeout(4000);
  check("the second tab tells no false loss", !/are not saved/.test(await text(second)), await text(second));
  await first.bringToFront();
  check("the first tab shows it too", await holds(first, before + 3));
  await second.bringToFront();
  await drop(second, "last.geojson", points("F"));
  await second.waitForTimeout(250);
  await second.close();
  await first.waitForTimeout(4000);
  const kept = await all(first);
  check("a tab closed right after an edit loses at most that edit", kept === before + 4 || kept === before + 3, kept);
  await first.close();
  const third = await context.newPage();
  await third.goto(`${origin}/map/`);
  await ready(third);
  check("the document opens again", await holds(third, kept), await text(third));
  check("it can still be saved", !/Not saved yet|cannot be saved|not saved/.test(await text(third)), (await text(third)).slice(-300));
  await drop(third, "again.geojson", points("G"));
  await third.waitForTimeout(3000);
  check("and takes another edit", await holds(third, kept + 1));
  if (shots) await third.screenshot({ path: `${shots}/shell-tabs.jpg`, type: "jpeg", quality: 60 });
});
const rows = (page) => page.evaluate(async () => {
  const database = await new Promise((done) => { const request = indexedDB.open("semio-outbox"); request.onsuccess = () => done(request.result); });
  const ids = new Set();
  globalThis.outboxRows = [];
  const look = () => { const request = database.transaction("entries").objectStore("entries").getAll(); request.onsuccess = () => { for (const row of request.result) if (!ids.has(row.id)) { ids.add(row.id); globalThis.outboxRows.push(row); } setTimeout(look, 0); }; };
  look();
});
const putBack = (page) => page.evaluate(async () => {
  const database = await new Promise((done) => { const request = indexedDB.open("semio-outbox"); request.onsuccess = () => done(request.result); });
  const transaction = database.transaction("entries", "readwrite");
  for (const { sequence, ...row } of globalThis.outboxRows) transaction.objectStore("entries").add({ ...row, writer: "closed-before-clearing" });
  await new Promise((done) => { transaction.oncomplete = done; });
  return globalThis.outboxRows.length;
});
for (const names of [["A"], ["A", "B", "C"]]) await part("replay", async (context) => {
  const label = `a tab gone between storing ${names.length} added feature(s) and clearing its outbox`;
  const first = await context.newPage();
  await first.goto(`${origin}/map/`);
  await ready(first);
  await drop(first, "base.geojson", points("base"));
  await until(first, (now) => now.includes("Saved in this browser"));
  await rows(first);
  await drop(first, "add.geojson", points(...names));
  check(`${label}: the edit is stored`, await count(first, 306 + names.length), await text(first));
  await first.waitForTimeout(4000);
  check(`${label}: the outbox held it`, await putBack(first) > 0);
  await first.close();
  const second = await context.newPage();
  await second.goto(`${origin}/map/`);
  await ready(second);
  check(`${label}: it opens with each feature once`, await count(second, 306 + names.length), (await text(second)).slice(-300));
  check(`${label}: it can still be saved`, !/Not saved yet|cannot be saved|not saved/.test(await text(second)), (await text(second)).slice(-300));
});
await part("chrome", async (context) => {
  const page = await context.newPage();
  await page.goto(`${origin}/map/`);
  await ready(page);
  for (const width of [768, 900, 1024, 1100, 1200, 1280]) {
    await page.setViewportSize({ width, height: 800 });
    await page.waitForTimeout(500);
    const covered = await page.evaluate(() => [...document.querySelectorAll("button")].filter((button) => { const box = button.getBoundingClientRect(); return box.top < 30 && box.width > 0 && box.height > 0; }).filter((button) => { const box = button.getBoundingClientRect(), hit = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2); return !(hit && (button.contains(hit) || hit.contains(button))); }).map((button) => button.ariaLabel ?? button.textContent));
    check(`nothing covers the top bar at ${width}`, covered.length === 0, covered);
    if (shots) await page.screenshot({ path: `${shots}/shell-${width}.jpg`, type: "jpeg", quality: 60, clip: { x: 0, y: 0, width, height: 120 } });
  }
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.waitForTimeout(500);
  for (const name of ["Settings", "History", "Command", "Inspection"]) {
    const button = page.getByRole("button", { name: new RegExp(`^${name}`) }).first();
    if (await button.getAttribute("aria-pressed") === "true" || await button.getAttribute("aria-expanded") === "true") { await button.click(); await page.waitForTimeout(500); }
    await button.focus();
    await page.keyboard.press("Enter");
    await page.waitForTimeout(900);
    check(`${name} opened by key takes the focus`, await page.evaluate(() => document.activeElement !== document.body && document.activeElement !== null));
    if (name === "Settings") {
      await page.getByRole("tab", { name: "Conflicts" }).click();
      await page.waitForTimeout(500);
      check("no conflict is said as such", /No conflicts/.test(await text(page)), "");
    }
    await page.keyboard.press("Escape");
    await page.waitForTimeout(700);
    check(`${name} gives it back on Escape`, await page.evaluate((wanted) => new RegExp(`^${wanted}`).test(document.activeElement?.ariaLabel ?? document.activeElement?.textContent ?? ""), name), await page.evaluate(() => document.activeElement?.outerHTML.slice(0, 200)));
  }
  await page.mouse.click(640, 400);
  await page.keyboard.press("Escape");
  check("the drawing still has its keys", await count(page, 305));
});
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
