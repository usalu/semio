/** 🖼️ The last picture against the page that replaces it: does anything jump or show something old at the handover, after the window layout, the page size or the
 * document changed. usage: last-picture-handover-run.mjs <url> [screenshot prefix]   ONLY=plain,closed,maximised,moved,resized,narrow,phone,panel,tabs,import,cold,menu */
import assert from "node:assert/strict";
import { close, session, sleep } from "./checks-lib.mjs";

const [url, out] = process.argv.slice(2);
const host = "#cad-play-shape .semio-world-3d-host";
const screenshot = (page, name) => out && page.screenshot({ path: `${out}-${name}.png`, timeout: 5000 }).catch(error => {
  console.warn(`Screenshot ${name}: ${error.message.split("\n")[0]}`);
});
/** What is on screen: the picture's windows and the editor's drawings, each with its rectangle and how many objects it draws. */
const look = page => page.evaluate(() => {
  const read = e => { const r = e.getBoundingClientRect(); return { at: [r.x, r.y, r.width, r.height].map(Math.round).join(","), n: JSON.parse(e.dataset.instancesJson ?? "[]").length }; };
  const all = [...document.querySelectorAll(".semio-world-3d-host")].filter(e => e.getBoundingClientRect().width);
  const picture = document.querySelector("[data-semio-last-picture]");
  return { picture: picture ? all.filter(e => picture.contains(e)).map(read) : null, real: all.filter(e => !picture?.contains(e)).map(read) };
}).catch(() => null);
const places = list => list.map(w => w.at).sort().join(" ");
/** How many objects each place draws: two windows that change places leave the rectangles alone and change this. */
const contents = list => [...list].sort((a, b) => a.at.localeCompare(b.at)).map(w => w.n).join("/");
const watchReload = async (s, name, during) => {
  const { page } = s;
  await page.reload({ waitUntil: "commit" });
  const t0 = Date.now();
  let first = null, last = null, after = null, acted = false, shot = 0;
  while (Date.now() - t0 < 90000) {
    const now = await look(page);
    if (now?.picture) {
      first ??= { ms: Date.now() - t0, ...now }; last = { ms: Date.now() - t0, ...now };
      if (during && !acted) { acted = true; await during(page); }
      if (shot++ % 3 === 0) await screenshot(page, `${name}-picture`);
    } else if (now?.real.some(w => w.n)) { after = { ms: Date.now() - t0, ...now }; if (first || Date.now() - t0 > 2000) break; }
    await sleep(60);
  }
  assert.ok(after, "The editable model did not reappear after reload");
  await screenshot(page, `${name}-handover`);
  await sleep(6000);
  const settled = await look(page);
  assert.ok(settled?.real.some(w => w.n), "The editable model disappeared during handover");
  await screenshot(page, `${name}-settled`);
  if (!first) return `no picture; editor after ${after?.ms} ms: ${settled.real.map(w => w.n).join("/")} objects`;
  const jump = places(last.picture) !== places(settled.real), stale = contents(last.picture) !== contents(settled.real);
  assert.ok(!jump, `Window positions changed at handover: ${places(last.picture)} → ${places(settled.real)}`);
  assert.ok(!stale, `Object counts changed at handover: ${contents(last.picture)} → ${contents(settled.real)}`);
  return `picture ${first.ms}–${last.ms} ms, editor ${after.ms} ms | same window places | objects ${contents(settled.real)}`;
};
const taken = () => sleep(14000);
const tab = (page, name) => page.locator("[data-slot=mode-dock-tab]").filter({ hasText: name }).first();
const cases = {
  plain: async s => {},
  closed: async s => { const t = await tab(s.page, "Energy").boundingBox(); await s.page.mouse.raw.click(t.x + t.width - 30, t.y + t.height / 2); },
  maximised: async s => { const t = await tab(s.page, "Shape").boundingBox(); await s.page.mouse.raw.click(t.x + t.width - 55, t.y + t.height / 2); },
  moved: async s => { const from = await tab(s.page, "Structure").boundingBox(), to = await tab(s.page, "Energy").boundingBox(); await s.page.mouse.raw.move(from.x + from.width - 10, from.y + from.height / 2); await s.page.mouse.down(); await s.page.mouse.raw.move(to.x + to.width + 80, to.y + to.height / 2, { steps: 20 }); await s.page.mouse.up(); },
  resized: async s => {},
  narrow: async s => {},
  phone: async s => {},
  panel: async s => {},
  tabs: async s => {},
  import: async s => {},
  cold: async s => {},
  menu: async s => {},
};
const only = process.env.ONLY?.split(",") ?? Object.keys(cases);
for (const name of only) {
  const s = await session(url), { page } = s;
  try {
    const size = name === "narrow" ? { width: 700, height: 900 } : name === "phone" ? { width: 390, height: 780 } : null;
    if (size) await page.setViewportSize(size);
    if (name === "cold") {
      await page.goto(url, { waitUntil: "commit" }); let seen = false, opened = false; const t0 = Date.now();
      while (Date.now() - t0 < 60000 && !opened) { const now = await look(page); seen ||= !!now?.picture; opened = now?.real.some(w => w.n); if (!opened) await sleep(100); }
      assert.ok(opened, "The editable model did not open on first visit");
      assert.ok(!seen, "A last picture appeared in a fresh browser context");
      console.log(`cold: editor opened in ${Date.now() - t0} ms`); continue;
    }
    await page.goto(url); await page.waitForSelector(".semio-world-3d-host[data-instances-json]", { timeout: 120000 }); await sleep(6000);
    if (!size) await s.box(95, 320);
    await sleep(2000); const stand = async () => { const now = (await look(page)).real; return places(now) + " " + contents(now); }; const laid = await stand(); await cases[name](s); await sleep(2000);
    if (["closed", "maximised", "moved"].includes(name) && await stand() === laid) throw new Error("the layout did not change: the case proves nothing");
    await page.mouse.raw.move(400, 300, { steps: 5 }); await taken();
    let during;
    if (name === "resized") await page.setViewportSize({ width: 1100, height: 700 });
    if (name === "panel") during = page => page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }).click({ timeout: 3000 }).then(() => console.log("  panel tab clicked during opening"), e => console.log("  panel tab not clickable during opening:", e.message.split("\n")[0].slice(0, 80)));
    if (name === "menu") during = async page => { await page.mouse.raw.click(42, 14); await sleep(400); console.log("  menu during opening: entries shown", await page.locator("[role^=menuitem]").count(), "| notice", JSON.stringify(await page.evaluate(() => document.querySelector("[data-semio-last-picture-notice]")?.textContent ?? "-"))); await screenshot(page, "menu-open"); await page.keyboard.press("Escape"); };
    if (name === "tabs") {
      const other = await s.context.newPage(); await other.goto(url); await other.waitForSelector(`${host}[data-instances-json]`, { timeout: 120000 }); await sleep(6000);
      const before = (await look(other)).real[0].n;
      await other.keyboard.press("Shift+B"); await sleep(500); for (const [x, y] of [[200, 385], [255, 407], [255, 345]]) { await other.mouse.click(x, y); await sleep(500); }
      await sleep(3000); console.log(`  second tab drew: ${before} → ${(await look(other)).real[0].n}, first tab shows ${(await look(page)).real[0].n}`); await taken();
    }
    if (name === "import") {
      const search = page.locator("#cad-play-shape").getByPlaceholder("Search entries");
      await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click(); await search.fill("port"); await sleep(600);
      const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("button", { name: "Import CAD File" }).click()]);
      const was = (await look(page)).real[0].n;
      await chooser.setFiles({ name: "cube.obj", mimeType: "model/obj", buffer: Buffer.from("o cube\n" + [[9, 9, 0], [10, 9, 0], [10, 10, 0], [9, 10, 0], [9, 9, 1], [10, 9, 1], [10, 10, 1], [9, 10, 1]].map(v => `v ${v.join(" ")}`).join("\n") + "\nf 1 4 3 2\nf 5 6 7 8\nf 1 2 6 5\nf 2 3 7 6\nf 3 4 8 7\nf 4 1 5 8\n") });
      const t0 = Date.now(); while (Date.now() - t0 < 30000 && (await look(page)).real[0].n === was) await sleep(100);
      console.log(`  import: ${was} → ${(await look(page)).real[0].n}, reload at once`);
    }
    console.log(`${name}: ${await watchReload(s, name, during)}`);
  } catch (error) {
    console.error(`${name}: ${error.message.split("\n")[0].slice(0, 200)}`);
    process.exitCode = 1;
  } finally {
    await s.close();
  }
}
await close();
