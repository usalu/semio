/** 🫂️ A group is picked and edited as one, a double click reaches a member; Escape clears panel and window; undo and redo answer when nothing is left.
 * usage: group-pick-run.mjs <url>   ONLY/SKIP=<case names as printed>; SHOT=<prefix> */
import { check, close, shape, sleep, text } from "./checks-lib.mjs";

const url = process.argv[2];
const A = [95, 320], B = [215, 385], C = [330, 335], D = [440, 330];
/** The same places in the Building window below the Shape window. */
const down = ([x, y]) => [x, y + 407];
const building = "#cad-play-building .semio-world-3d-host";
const picked = (s, of = shape) => s.page.evaluate(sel => JSON.parse(document.querySelector(sel).dataset.selectionJson ?? "{}").selectedIds ?? [], of);
const off = async s => { await s.settle(); await s.click(20, 250); await sleep(600); };
const at = async (s, place, options) => { await s.page.mouse.click(...place, options); await sleep(900); };
const shift = async (s, run) => { await s.page.keyboard.down("Shift"); await run(); await s.page.keyboard.up("Shift"); await sleep(600); };
/** Three boxes on a fresh document, grouped with the key; answers their ids. */
const grouped = async s => {
  await s.open();
  const before = new Set((await s.snap()).map(o => o.id));
  for (const place of [A, B, C]) await s.box(...place);
  const ids = (await s.snap()).map(o => o.id).filter(id => !before.has(id));
  if (ids.length !== 3) throw new Error(`${ids.length} of 3 boxes drawn`);
  await off(s); await at(s, A); await shift(s, async () => { await at(s, B); await at(s, C); });
  await s.page.keyboard.press("Meta+g"); await sleep(2500);
  await off(s);
  return ids;
};
const same = (a, b) => text([...a].sort()) === text([...b].sort());
const expect = async (s, ids, what) => { const now = await picked(s); return same(now, ids) ? null : `${what}: ${now.length} selected (${now.filter(id => ids.includes(id)).length} of the ${ids.length} expected)`; };
const changedOf = (base, now) => { const held = new Map(now.map(o => [o.id, text(o)])); return { changed: base.filter(o => held.has(o.id) && held.get(o.id) !== text(o)).length, gone: base.filter(o => !held.has(o.id)).length, added: now.filter(o => !base.some(b => b.id === o.id)).length }; };
const menu = async (s, item, sub) => {
  await s.page.mouse.click(...A, { button: "right" }); await sleep(800);
  const row = name => s.page.locator("[role^=menuitem]").filter({ hasText: name }).last();
  for (const step of [/^\W*\d*\W*Actions/, sub]) { if (await s.page.locator("[role^=menuitem]").filter({ hasText: item }).count()) break; if (step && await row(step).count()) { await row(step).hover(); await sleep(700); } }
  await row(item).click({ timeout: 5000 }); await sleep(800);
};
const transform = word => async s => { await s.interaction(word); await s.page.keyboard.press("Enter"); await sleep(700); await s.click(150, 390); await s.page.keyboard.type(word === "rotate" ? "30" : "2"); await s.page.keyboard.press("Enter"); };
const edits = {
  move: { run: s => s.page.keyboard.press("ArrowRight"), want: { changed: 3, gone: 0, added: 0 } },
  rotate: { run: transform("rotate"), want: { changed: 3, gone: 0, added: 0 } },
  scale: { run: transform("scale"), want: { changed: 3, gone: 0, added: 0 } },
  delete: { run: s => s.page.keyboard.press("Delete"), want: { changed: 0, gone: 3, added: 0 } },
  duplicate: { run: s => menu(s, /Duplicate|Duplizieren/), want: { changed: 0, gone: 0, added: 3 } },
  "copy-paste": { run: async s => { await s.page.keyboard.press("Meta+c"); await sleep(900); await s.page.keyboard.press("Meta+v"); }, want: { changed: 0, gone: 0, added: 3 } },
  hide: { run: s => menu(s, /Hide Selected|Auswahl ausblenden/, /Visibility|Sichtbarkeit/), want: { changed: 0, gone: 3, added: 0 } },
  lock: { run: s => menu(s, /Lock Selected|Auswahl sperren/, /Visibility|Sichtbarkeit/), want: { changed: 3, gone: 0, added: 0 } },
};
for (const [name, place] of [["click-first", A], ["click-middle", B], ["click-last", C]]) await check(url, name, async s => { const ids = await grouped(s); await at(s, place); return (await expect(s, ids, "click")) ?? "ok"; });
await check(url, "shift-adds-cmd-removes", async s => {
  const ids = await grouped(s);
  await s.box(...D); await off(s);
  await at(s, D); const lone = await picked(s);
  await shift(s, () => at(s, B));
  const added = await expect(s, [...ids, ...lone], "shift on a member adds the group");
  if (added) return `FAILS: ${added}`;
  await s.page.keyboard.down("Meta"); await at(s, A); await s.page.keyboard.up("Meta"); await sleep(600);
  const removed = await expect(s, lone, "Cmd-click on a member removes the group");
  return removed ? `FAILS: ${removed}` : "ok";
});
await check(url, "marquee-one-member", async s => {
  const ids = await grouped(s);
  await shift(s, async () => { await s.page.mouse.move(60, 260); await s.page.mouse.down(); await s.page.mouse.move(180, 365, { steps: 10 }); await s.page.mouse.up(); });
  await sleep(1500);
  const now = await picked(s);
  return ids.every(id => now.includes(id)) ? `ok (${now.length} selected)` : `FAILS: ${now.filter(id => ids.includes(id)).length} of 3 members selected`;
});
await check(url, "select-all", async s => {
  const ids = await grouped(s);
  await s.page.keyboard.press("Meta+a"); await sleep(2500);
  const now = await picked(s), all = await s.count();
  return ids.every(id => now.includes(id)) && now.length === all ? `ok (${now.length} of ${all})` : `FAILS: ${now.length} of ${all} selected`;
});
await check(url, "double-click-member", async s => {
  const ids = await grouped(s);
  await s.page.mouse.dblclick(...B); await sleep(2500);
  const one = await picked(s);
  if (one.length !== 1 || !ids.includes(one[0])) return `FAILS: ${one.length} selected after the double click`;
  const base = await s.snap();
  await s.page.keyboard.press("ArrowRight"); await sleep(2000);
  const moved = changedOf(base, await s.snap()).changed;
  return moved === 1 ? "ok (one selected, one moved)" : `FAILS: one selected, ${moved} moved`;
});
for (const [name, { run, want }] of Object.entries(edits)) await check(url, `group-${name}`, async s => {
  await grouped(s);
  await at(s, A);
  const base = await s.snap();
  await s.said();
  await run(s);
  const changed = await s.until(state => text(state) !== text(base));
  if (!changed) return `FAILS: nothing changed; said: ${await s.said() || "nothing"}`;
  await sleep(1500);
  const after = await s.snap(), got = changedOf(base, after);
  if (text(got) !== text(want)) return `FAILS: ${text(got)} instead of ${text(want)}; said: ${await s.said()}`;
  await s.settle();
  await s.page.keyboard.press("Meta+z"); const undone = await s.until(state => text(state) === text(base));
  await s.page.keyboard.press("Meta+Shift+z"); const redone = undone && await s.until(state => text(state) === text(after));
  return undone && redone ? "ok (one undo, one redo)" : `FAILS: undo ${undone ? "ok" : "no"}, redo ${redone ? "ok" : "no"}`;
});
await check(url, "locked-member-stays", async s => {
  const ids = await grouped(s);
  await s.page.mouse.dblclick(...A); await sleep(2000);
  await menu(s, /Lock Selected|Auswahl sperren/, /Visibility|Sichtbarkeit/); await sleep(2000);
  const locked = (await s.snap()).filter(o => o.disabled && ids.includes(o.id)).map(o => o.id);
  if (locked.length !== 1) return `NOT POSSIBLE: ${locked.length} members locked after locking one`;
  await off(s); await at(s, B);
  const base = await s.snap();
  await s.said();
  await s.page.keyboard.press("ArrowRight"); await sleep(3000);
  const now = await s.snap(), said = await s.said();
  const stayed = text(now.find(o => o.id === locked[0])) === text(base.find(o => o.id === locked[0])), moved = changedOf(base, now).changed;
  return stayed && moved === 2 && said ? `ok (said: ${said.slice(0, 100)})` : `FAILS: locked ${stayed ? "stayed" : "MOVED"}, ${moved} moved, said: ${said.slice(0, 100) || "nothing"}`;
});
await check(url, "group-in-building", async s => {
  await s.open();
  const roof = [335, 590], floor = [260, 737];
  await at(s, roof); await shift(s, () => at(s, floor));
  const two = await picked(s, building);
  if (two.length !== 2) return `NOT POSSIBLE: ${two.length} building elements selected by click and Shift-click`;
  await s.page.keyboard.press("Meta+g"); await sleep(2500);
  await s.settle(); await at(s, down([20, 250])); await at(s, roof);
  const now = await picked(s, building);
  return same(now, two) ? "ok (a click on one selects both)" : `FAILS: ${now.length} selected in Building`;
});
await check(url, "escape-clears-both", async s => {
  await grouped(s);
  await at(s, A); await s.inspect();
  await s.page.keyboard.press("Escape"); await sleep(3000);
  const window = (await picked(s)).length;
  const panel = await s.page.evaluate(() => document.body.innerText.includes("Select an object to edit its properties"));
  const base = await s.snap();
  await s.page.locator(shape).focus().catch(() => {});
  await s.page.keyboard.press("ArrowRight"); await sleep(2500);
  const moved = changedOf(base, await s.snap()).changed;
  return window === 0 && panel && moved === 0 ? "ok" : `FAILS: window keeps ${window}, panel ${panel ? "cleared" : "keeps"}, arrow moved ${moved}`;
});
await check(url, "nothing-left-answers", async s => {
  await s.open();
  const nothing = said => /nothing|nichts/i.test(said);
  const press = async key => { await s.said(); await s.page.keyboard.press(key); await sleep(4000); return s.said(); };
  const problems = [];
  const first = await press("Meta+z"), second = await press("Meta+Shift+z");
  if (!nothing(first)) problems.push(`undo of nothing: ${first || "silent"}`);
  if (!nothing(second)) problems.push(`redo of nothing: ${second || "silent"}`);
  const base = await s.count();
  await s.box(...A);
  for (const [key, count] of [["Meta+z", base], ["Meta+Shift+z", base + 1], ["Meta+z", base], ["Meta+Shift+z", base + 1]]) {
    const said = await press(key);
    if (await s.count() !== count) problems.push(`${key} did not act`);
    else if (nothing(said)) problems.push(`${key} acted and said "${said.slice(0, 60)}"`);
  }
  const last = await press("Meta+Shift+z");
  if (!nothing(last)) problems.push(`redo past the end: ${last || "silent"}`);
  return problems.length ? `FAILS: ${problems.join("; ")}` : "ok";
});
await close();
