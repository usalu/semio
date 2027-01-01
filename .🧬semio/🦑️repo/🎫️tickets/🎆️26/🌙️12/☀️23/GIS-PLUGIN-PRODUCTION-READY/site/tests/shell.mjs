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
  for (const [language, locale, labels, routes] of [
    ["Deutsch", "de", [/\bAnsicht\b/, /\bBefehl\b/], [["Karte", "map", "Karte"], ["Gelände", "terrain", "Geländeansicht", "Wasserstand"]]],
    ["English", "en", [/\bView\b/, /\bCommand\b/], [["Map", "map", "Map"], ["Terrain", "terrain", "Terrain view", "Water level"]]],
  ]) {
    const landing = await context.newPage();
    try {
      await landing.goto(`${origin}/`);
      await landing.getByRole("button", { name: language, exact: true }).click();
      await landing.reload();
      check(`${language}: the landing choice survives reload`, await landing.getByRole("button", { name: language, exact: true }).getAttribute("aria-pressed") === "true" && await landing.locator("html").getAttribute("lang") === locale);
    } catch (error) { check(`${language}: landing`, false, String(error)); } finally { await landing.close(); }
    for (const [link, route, drawing, water] of routes) {
      const page = await context.newPage();
      try {
        await page.goto(`${origin}/`);
        check(`${language}: landing retains the choice before ${route}`, await page.getByRole("button", { name: language, exact: true }).getAttribute("aria-pressed") === "true");
        await page.getByRole("link", { name: link, exact: true }).click();
        const verify = async (stage) => {
          await ready(page);
          check(`${language} ${route}: shell language ${stage}`, ...(await until(page, (content) => labels.every((label) => label.test(content)))));
          const surface = route === "map" ? page.locator("canvas[role=application]:visible") : page.getByRole("group", { name: drawing, exact: true });
          check(`${language} ${route}: localized drawing ${stage}`, route === "map" ? await surface.count() === 1 && await surface.getAttribute("aria-label") === drawing : await surface.count() === 1 && await surface.isVisible());
          if (water) {
            const control = page.locator('[data-slot="terrain-water-control"] input[type=checkbox]');
            await control.waitFor({ state: "attached", timeout: 15000 });
            if (!(await control.isVisible())) await control.locator("xpath=ancestor::details[1]/summary").click();
            check(`${language} ${route}: localized water control ${stage}`, await page.getByRole("checkbox", { name: water, exact: true }).count() === 1 && await control.isVisible());
          }
        };
        await verify("on entry");
        await page.reload();
        await verify("after reload");
      } catch (error) { check(`${language} ${route}: language route`, false, String(error)); } finally { await page.close(); }
    }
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
  const waitState = async (page, wanted, timeout = 45000) => {
    try { await page.waitForFunction((value) => document.querySelector("[data-semio-save-state]")?.getAttribute("data-semio-save-state") === value, wanted, { timeout }); return true; }
    catch { return false; }
  };
  const requireCheck = (name, passed, seen = "") => { check(name, passed, seen); if (!passed) throw new Error(name); };
  const all = async (page) => { await page.bringToFront(); for (let turn = 0; turn < 8; turn++) { await page.keyboard.press("ControlOrMeta+a"); await page.waitForTimeout(1200); const found = /\\b(\\d+) features selected/.exec(await text(page)); if (found) return Number(found[1]); } return NaN; };
  const holds = async (page, wanted) => { for (let turn = 0; turn < 4; turn++) if (await all(page) === wanted) return true; return false; };
  const takeover = async (page) => {
    await page.bringToFront();
    await page.getByRole("menubar", { name: "Menu bar" }).getByRole("menuitem", { name: "File", exact: true }).click();
    await page.getByRole("menuitem", { name: /^Edit here/ }).click();
    await ready(page);
  };
  const locks = (page) => page.evaluate(async () => navigator.locks ? await navigator.locks.query() : null);
  await first.goto(`${origin}/map/`);
  await ready(first);
  await drop(first, "three.geojson", points("A", "B", "C"));
  requireCheck("the first writer imports all three features", await holds(first, 308), await text(first));
  requireCheck("the first writer saves its import", await waitState(first, "saved"), await text(first));
  await first.addInitScript(() => { const look = () => { if (/could not be opened/.test(document.body?.innerText ?? "")) globalThis.flashed = true; requestAnimationFrame(look); }; look(); });
  await first.reload();
  await ready(first);
  requireCheck("a reload tells no failure", !(await first.evaluate(() => globalThis.flashed === true)));
  requireCheck("the first import survives reload", await holds(first, 308), await text(first));
  requireCheck("the first tab is the writer", await waitState(first, "saved"), await text(first));

  const second = await context.newPage();
  await second.goto(`${origin}/map/`);
  await ready(second);
  requireCheck("the second tab opens the same saved features", await holds(second, 308), await text(second));
  requireCheck("the second tab reports that another tab saves", await waitState(second, "browser-follower"), await text(second));
  console.log("locks before live takeover", JSON.stringify(await locks(second)));
  await takeover(second);
  requireCheck("the second tab becomes writer while the first is open", await waitState(second, "saved"), await text(second));
  requireCheck("the former writer becomes a follower", await waitState(first, "browser-follower"), await text(first));
  requireCheck("live takeover preserves the original import", await holds(second, 308), await text(second));
  await drop(first, "refused.geojson", points("refused"));
  check("the former writer cannot change the document", await holds(first, 308) && await holds(second, 308), await text(first));
  await drop(second, "more.geojson", points("D", "E"));
  requireCheck("the elected writer applies both edits", await holds(second, 310), await text(second));
  requireCheck("the elected writer saves both edits", await waitState(second, "saved"), await text(second));
  check("the follower sees the saved edits", await holds(first, 310), await text(first));
  check("the follower reports no false loss", !/are not saved|could not be opened/i.test(await text(first)), await text(first));

  const beforeClose = await locks(first);
  console.log("locks before writer close", JSON.stringify(beforeClose));
  await second.close();
  const held = beforeClose?.held?.filter((lock) => lock.mode === "exclusive" && /semio.*:/.test(lock.name)).map((lock) => lock.name) ?? [];
  if (held.length) {
    try { await first.waitForFunction(async (names) => { const current = await navigator.locks.query(); return names.every((name) => !(current.held ?? []).some((lock) => lock.name === name)); }, held, { timeout: 15000 }); }
    catch { check("the closed writer releases its document lock", false, await locks(first)); }
  }
  console.log("locks after writer close", JSON.stringify(await locks(first)));
  requireCheck("the remaining tab stays a follower until takeover", await waitState(first, "browser-follower"), await text(first));
  await takeover(first);
  requireCheck("the remaining tab becomes writer after close", await waitState(first, "saved"), await text(first));
  requireCheck("takeover after close preserves every saved feature", await holds(first, 310), await text(first));
  await drop(first, "last.geojson", points("F"));
  requireCheck("the new writer applies its edit", await holds(first, 311), await text(first));
  requireCheck("the new writer saves its edit", await waitState(first, "saved"), await text(first));
  await first.close();

  const third = await context.newPage();
  await third.goto(`${origin}/map/`);
  await ready(third);
  requireCheck("reopen retains exactly all six imported features", await holds(third, 311), await text(third));
  check("the reopened document can be saved", await waitState(third, "saved"), await text(third));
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
  const file = page.getByRole("menubar", { name: "Menu bar" }).getByRole("menuitem", { name: "File", exact: true });
  await file.press("Enter");
  const fileMenu = page.getByRole("menu", { name: "File", exact: true });
  await fileMenu.waitFor({ state: "visible" });
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await page.waitForFunction(() => /Documents in this browser/.test(document.activeElement?.textContent ?? ""));
  await page.keyboard.press("Enter");
  const library = page.getByRole("region", { name: "Documents in this browser", exact: true });
  await library.waitFor({ state: "visible" });
  const control = (prefix) => page.waitForFunction((name) =>
    document.activeElement?.closest("[data-semio-document-library]") && document.activeElement?.ariaLabel?.startsWith(name),
  prefix);
  await control("Open ");
  await page.keyboard.press("ArrowRight");
  await control("Rename ");
  await page.keyboard.press("ArrowLeft");
  await control("Open ");
  await page.keyboard.press("F2");
  await library.getByRole("textbox", { name: "Name", exact: true }).waitFor({ state: "visible" });
  await page.keyboard.press("Escape");
  await control("Rename ");
  await page.keyboard.press("Escape");
  await library.waitFor({ state: "hidden" });
  const fileId = await file.getAttribute("id");
  await page.waitForFunction((id) => document.activeElement?.id === id, fileId);
  check("document library gives visible keyboard focus back to File", await file.evaluate((element) => element.matches(":focus-visible")));

  await page.mouse.click(640, 400);
  await page.keyboard.press("Escape");
  check("the drawing still has its keys", await count(page, 305));
});
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
