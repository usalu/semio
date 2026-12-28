/** 📥️ The house and a small document (box, sphere, difference) out as JSON and into a new document; a broken and an empty file.
 * usage: json-import-run.mjs <url>   ONLY/SKIP=house,small,broken,empty; SHOT=<prefix>; KEEP=<folder> keeps the exported files. */
import { readFileSync, writeFileSync } from "node:fs";
import { check, close, sleep, text } from "./checks-lib.mjs";

const url = process.argv[2];
const actions = async s => {
  const search = s.page.locator("#cad-play-shape").getByPlaceholder("Search entries");
  if (!await search.isVisible().catch(() => false)) await s.page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
  await search.fill("port"); await sleep(600);
};
const exported = async s => {
  await actions(s);
  const [download] = await Promise.all([s.page.waitForEvent("download", { timeout: 120000 }), s.page.getByRole("button", { name: /^Export JSON/ }).click()]);
  const buffer = readFileSync(await download.path());
  await s.settle();
  return buffer;
};
const imported = async (s, buffer) => {
  await actions(s);
  const [chooser] = await Promise.all([s.page.waitForEvent("filechooser", { timeout: 20000 }), s.page.getByRole("button", { name: "Import CAD File" }).click()]);
  await s.said(); s.logs.length = 0;
  await chooser.setFiles({ name: "model.json", mimeType: "application/json", buffer });
  await s.settle();
};
/** An object without its identity: what an import must carry over. */
const look = o => text([o.label, o.color, o.position, o.rotation, o.scale, o.geometry]);
const added = (before, after) => { const known = new Set(before.map(o => o.id)); return after.filter(o => !known.has(o.id)); };
const missing = (wanted, got) => { const rest = got.map(look); return wanted.filter(o => { const at = rest.indexOf(look(o)); if (at < 0) return true; rest.splice(at, 1); return false; }); };
/** Every name and label of a model file and how many layers it lists, wherever they sit. */
const named = buffer => {
  const names = [], layers = [];
  const walk = (value, key) => {
    if (Array.isArray(value)) { if (key === "layers") layers.push(value.length); value.forEach(item => walk(item)); }
    else if (value && typeof value === "object") for (const [k, v] of Object.entries(value)) walk(v, k);
    else if ((key === "name" || key === "label") && value) names.push(value);
  };
  walk(JSON.parse(buffer.toString()));
  return { names: names.sort(), layers };
};
const roundtrip = build => async s => {
  await s.open();
  await build(s);
  const source = await s.snap(), file = await exported(s);
  if (process.env.KEEP) writeFileSync(`${process.env.KEEP}/model-${source.length}.json`, file);
  await s.newDocument();
  const base = await s.snap();
  await imported(s, file);
  const after = await s.until(state => state.length >= base.length + source.length, 180000);
  if (!after) return `FAILS: ${(await s.count()) - base.length} of ${source.length} objects arrived; ${await s.said()}; ${[...new Set(s.logs)].slice(-2).join(" ; ")}`;
  await sleep(3000);
  const got = added(base, await s.snap()), lost = missing(source, got);
  const again = named(await exported(s)), first = named(file);
  const names = first.names.filter(n => !again.names.includes(n));
  const problems = [got.length !== source.length && `${got.length} objects instead of ${source.length}`, lost.length && `${lost.length} differ, e.g. ${look(lost[0]).slice(0, 160)}`, names.length && `names gone: ${names.slice(0, 4)}`, base.length === 0 && text(again.layers) !== text(first.layers) && `layers ${text(first.layers)} → ${text(again.layers)}`].filter(Boolean);
  const whole = (await s.snap()).length;
  await s.box(95, 320);
  if (!await s.until(state => state.length === whole + 1)) return `FAILS after import: a box cannot be drawn; ${await s.said()}`;
  await s.page.keyboard.press("Meta+z"); const undone = await s.until(state => state.length === whole);
  await s.page.keyboard.press("Meta+Shift+z"); const redone = undone && await s.until(state => state.length === whole + 1);
  const drawn = await s.snap();
  await s.reload();
  const back = await s.until(state => state.length === drawn.length, 60000);
  if (!undone || !redone) problems.push(`undo ${undone ? "ok" : "FAILS"}, redo ${redone ? "ok" : "FAILS"}`);
  if (!back || missing(drawn, back).length) problems.push(`after reload ${back ? missing(drawn, back).length + " differ" : (await s.count()) + " of " + drawn.length + " objects"}`);
  return problems.length ? `FAILS: ${problems.join("; ")}` : `ok (${source.length} objects in, box, undo, redo, reload)`;
};
const refused = content => async s => {
  await s.open();
  const before = await s.snap();
  await imported(s, Buffer.from(content));
  await sleep(6000);
  const said = await s.said(), after = await s.snap();
  if (text(after) !== text(before)) return `FAILS: the document changed (${before.length} → ${after.length})`;
  if (!said) return `FAILS: SILENT; ${[...new Set(s.logs)].slice(-2).join(" ; ")}`;
  await s.box(95, 320);
  return await s.until(state => state.length === before.length + 1) ? `ok (said: ${said.slice(0, 120)})` : `FAILS: said "${said.slice(0, 80)}" but drawing is dead`;
};
const small = async s => {
  await s.newDocument();
  await s.box(95, 320);
  await s.interaction("sphere"); await s.click(215, 370); await s.click(245, 385); await sleep(1200);
  const solids = await s.count();
  await s.box(120, 330);
  await s.interaction("difference"); await s.click(105, 310); await s.page.keyboard.press("Enter"); await sleep(900); await s.click(160, 325); await s.page.keyboard.press("Enter"); await sleep(2500);
  await s.settle();
  console.log(`  small document: ${await s.count()} objects (${solids} before the difference's two boxes)`);
};
await check(url, "house", roundtrip(async () => {}));
await check(url, "small", roundtrip(small));
await check(url, "broken", refused('{"models": [ this is not json'));
await check(url, "empty", refused(""));
await close();
