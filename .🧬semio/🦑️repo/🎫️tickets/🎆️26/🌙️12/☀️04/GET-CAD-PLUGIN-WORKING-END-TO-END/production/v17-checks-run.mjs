/** ☑️ Select All in every state, verbs right after a delete, two JSON imports in a row, STEP after JSON and a cancelled file choice.
 * usage: v17-checks-run.mjs <url>   ONLY/SKIP=<case names>; SHOT=<prefix> */
import { readFileSync } from "node:fs";
import { check, close, sleep, text } from "./checks-lib.mjs";

const url = process.argv[2];
const A = [95, 320], B = [215, 385];
const notice = said => said.replace(/\d+ selected|Step: Ready|●Unsaved changes|Saving in this browser|[|\s]/g, "").length > 0;
const menu = async (s, root, name) => { await s.page.getByText(root, { exact: true }).first().click(); await sleep(800); await s.page.locator("[role^=menuitem]").filter({ hasText: name }).first().click(); await sleep(2000); };
const context = async (s, at, item, sub) => {
  await s.page.mouse.click(...at, { button: "right" }); await sleep(800);
  const row = name => s.page.locator("[role^=menuitem]").filter({ hasText: name }).last();
  for (const step of [/^\W*\d*\W*Actions/, sub]) { if (await s.page.locator("[role^=menuitem]").filter({ hasText: item }).count()) break; if (step && await row(step).count()) { await row(step).hover(); await sleep(700); } }
  await row(item).click({ timeout: 5000 }); await sleep(1500);
};
const off = async s => { await s.settle(); await s.click(20, 250); await sleep(600); };
const two = async s => { await s.open(); await s.box(...A); await s.box(...B); await off(s); };
const selected = async s => (await s.selected()).length;
const ways = { "cmd+a": s => s.page.keyboard.press("Meta+a"), "ctrl+a": s => s.page.keyboard.press("Control+a"), menu: s => menu(s, "Actions", "Select All") };
for (const [way, press] of Object.entries(ways)) await check(url, `select all ${way}`, async s => {
  await two(s);
  await press(s); await sleep(3000);
  const all = await s.count(), got = await selected(s);
  return got === all ? `ok (${got} of ${all})` : `FAILS: ${got} of ${all} selected; said: ${await s.said() || "nothing"}`;
});
await check(url, "select all, escape, delete, one undo", async s => {
  await two(s);
  const base = await s.snap();
  await s.page.keyboard.press("Meta+a"); await sleep(3000);
  await s.page.keyboard.press("Escape"); await sleep(2500);
  const cleared = await selected(s);
  if (cleared) { await s.page.keyboard.press("Escape"); await sleep(2500); }
  if (await selected(s)) return `FAILS: ${await selected(s)} still selected after Escape`;
  await s.page.keyboard.press("Meta+a"); await sleep(3000);
  await s.page.keyboard.press("Delete");
  if (!await s.until(state => state.length === 0, 20000)) return `FAILS: ${await s.count()} objects left after Delete; said: ${await s.said()}`;
  await s.page.keyboard.press("Meta+z");
  return await s.until(state => text(state) === text(base), 30000) ? `ok (${base.length} deleted and back with one undo${cleared ? "; a second Escape was needed" : ""})` : `FAILS: one undo gives ${await s.count()} of ${base.length}`;
});
await check(url, "select all in an empty document", async s => {
  await s.open(); await s.newDocument();
  await s.said();
  await s.page.keyboard.press("Meta+a"); await sleep(3000);
  const n = await s.count(), got = await selected(s), said = await s.said();
  return got === n ? `ok (${got} of ${n}; said: ${said.slice(0, 80) || "nothing"})` : `FAILS: ${got} of ${n}`;
});
for (const [state, item, held] of [["hidden", /Hide Selected/, o => o], ["locked", /Lock Selected/, o => o]]) await check(url, `select all with one ${state}`, async s => {
  await two(s);
  await s.click(...A); await context(s, A, item, /Visibility/); await off(s);
  await s.page.keyboard.press("Meta+a"); await sleep(3000);
  const objects = await s.snap(), got = await selected(s), open = objects.filter(o => !o.disabled).length;
  return got === objects.length || got === open ? `ok (${got} selected; ${objects.length} drawn, ${objects.length - open} locked)` : `FAILS: ${got} selected; ${objects.length} drawn, ${open} unlocked`;
});
await check(url, "select all with a group", async s => {
  await two(s);
  await s.click(...A); await s.page.keyboard.down("Shift"); await s.click(...B); await s.page.keyboard.up("Shift"); await s.page.keyboard.press("Meta+g"); await sleep(2500); await off(s);
  await s.page.keyboard.press("Meta+a"); await sleep(3000);
  const all = await s.count(), got = await selected(s);
  return got === all ? `ok (${got} of ${all})` : `FAILS: ${got} of ${all}`;
});
for (const [name, press] of [["nudge", s => s.page.keyboard.press("ArrowRight")], ["duplicate", s => menu(s, "Actions", "Duplicate Object")], ["delete", s => s.page.keyboard.press("Delete")]]) await check(url, `${name} right after a delete`, async s => {
  await two(s);
  await s.click(...A);
  const had = await s.count();
  await s.page.keyboard.press("Delete");
  const base = await s.until(state => state.length === had - 1, 15000);
  if (!base) return `NOT POSSIBLE: ${await s.count()} objects after deleting one box`;
  await s.said();
  await press(s); await sleep(3000);
  const now = await s.snap(), said = await s.said();
  if (text(now) !== text(base)) return `FAILS: the document changed (${base.length} → ${now.length})`;
  return notice(said) ? `ok (said: ${said.slice(0, 100)})` : "FAILS: SILENT";
});
await check(url, "nudge in the same instant as a delete", async s => {
  await two(s);
  await s.click(...A);
  const had = await s.count();
  await s.said();
  await s.page.keyboard.press("Delete"); await s.page.keyboard.press("ArrowRight");
  const base = await s.until(state => state.length === had - 1, 15000);
  if (!base) return `FAILS: ${await s.count()} of ${had - 1} objects`;
  await sleep(3000);
  const said = await s.said();
  if (text(await s.snap()) !== text(base)) return "FAILS: the arrow changed the document";
  return `ok (document as after the delete; said: ${said.slice(0, 100) || "nothing"})`;
});
const actions = async s => { const search = s.page.locator("#cad-play-shape").getByPlaceholder("Search entries"); if (!await search.isVisible().catch(() => false)) await s.page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click(); await search.fill("port"); await sleep(600); };
const exported = async (s, label) => { await actions(s); const [download] = await Promise.all([s.page.waitForEvent("download", { timeout: 120000 }), s.page.getByRole("button", { name: new RegExp(`^Export ${label}`) }).click()]); return { name: download.suggestedFilename(), buffer: readFileSync(await download.path()) }; };
const choose = async s => { await actions(s); const [chooser] = await Promise.all([s.page.waitForEvent("filechooser", { timeout: 20000 }), s.page.getByRole("button", { name: "Import CAD File" }).click()]); return chooser; };
const give = async (s, chooser, file, mimeType = "application/octet-stream") => chooser.setFiles({ name: file.name, mimeType, buffer: file.buffer });
await check(url, "two JSON imports, then STEP, then a cancelled choice", async s => {
  await s.open();
  const json = await exported(s, "JSON"), step = await exported(s, "STEP"), had = await s.count();
  await s.newDocument();
  const base = await s.count(), steps = [];
  for (const [label, file, grows] of [["JSON", json, had], ["JSON again", json, had], ["STEP after JSON", step, 1]]) {
    const before = await s.count();
    await s.said();
    await give(s, await choose(s), file);
    if (!await s.until(state => state.length >= before + grows, 240000)) return `FAILS: ${label}: ${await s.count() - before} objects arrived; said: ${(await s.said()).slice(-200)}`;
    await sleep(4000);
    steps.push(`${label} +${await s.count() - before}`);
  }
  const before = await s.count();
  const cancelled = await choose(s); await cancelled.setFiles([]); await sleep(4000);
  if (await s.count() !== before) return "FAILS: a cancelled choice changed the document";
  await s.settle(); await s.box(...A);
  if (!await s.until(state => state.length === before + 1)) return `FAILS: no box after the cancelled choice; ${await s.said()}`;
  await give(s, await choose(s), json);
  return await s.until(state => state.length >= before + 1 + had, 240000) ? `ok (from ${base}: ${steps.join(", ")}; cancel, box, import again)` : `FAILS: the import after a cancelled choice brought ${await s.count() - before - 1}`;
});
const pair = async s => { await two(s); await s.click(...A); await s.page.keyboard.down("Shift"); await s.click(...B); await s.page.keyboard.up("Shift"); await sleep(600); };
for (const word of ["group", "gruppieren", "Group"]) await check(url, `search "${word}"`, async s => {
  await pair(s);
  await s.said();
  await s.search(word); await sleep(2000);
  await off(s); await s.click(...A); await sleep(800);
  const got = await selected(s);
  return got === 2 ? "ok (grouped)" : `FAILS: a click on one then selects ${got}; said: ${(await s.said()).slice(-160)}`;
});
for (const word of ["box", "sphere", "cylinder", "circle", "line", "polyline", "rectangle", "move", "rotate", "scale", "fillet", "chamfer", "polar", "grid", "mirror", "copy", "difference"]) await check(url, `catalogue tool "${word}"`, async s => {
  await s.open(); await s.said();
  await s.interaction(word); await sleep(1500);
  const step = await s.step();
  return step !== "-" ? `ok (${step.slice(6, 60)})` : `FAILS: no step; said: ${(await s.said()).slice(-160)}`;
});
for (const word of ["delete", "duplicate", "delete object", "löschen"]) await check(url, `search verb "${word}"`, async s => {
  await two(s); await s.click(...A); const base = await s.snap(); await s.said();
  await s.search(word); await sleep(2500);
  const now = await s.count(), said = await s.said();
  return now !== base.length ? `ok (${base.length} → ${now})` : `FAILS: nothing changed; step ${await s.step()}; said: ${said.slice(-160)}`;
});
await check(url, "no command while a tool waits for a value", async s => {
  await pair(s);
  const base = await s.snap();
  await s.page.keyboard.press("Shift+B"); await sleep(800); await s.click(150, 390); await sleep(1500);
  await s.said();
  await s.page.keyboard.type("group", { delay: 80 }); await s.page.keyboard.press("Enter"); await sleep(2500);
  const step = await s.step(), said = await s.said();
  await s.settle(); await off(s); await s.click(...A); await sleep(800);
  return (await selected(s)) === 1 && text(await s.snap()) === text(base) && step !== "-" ? `ok (tool kept: ${step.slice(6, 50)}; said: ${said.slice(-100) || "nothing"})` : `FAILS: step ${step}, ${await selected(s)} selected after a click`;
});
await close();
