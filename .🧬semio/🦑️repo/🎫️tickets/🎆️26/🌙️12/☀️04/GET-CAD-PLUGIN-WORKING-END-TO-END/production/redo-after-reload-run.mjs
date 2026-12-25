/** ↪️ Redo after a reload: 4 boxes, 2 undone, reload, redo as the FIRST key; then the same with an edit in between, where redo must do nothing and say so.
 * usage: redo-after-reload-run.mjs <url>   ONLY/SKIP=redo-first,edit-between; SHOT=<prefix> */
import { check, close, sleep, text } from "./checks-lib.mjs";

const url = process.argv[2];
const places = [[60, 330], [130, 345], [200, 360], [270, 375]];
const four = async s => {
  await s.open();
  const base = await s.count();
  for (const at of places) await s.box(...at);
  if (await s.count() !== base + 4) throw new Error(`only ${await s.count() - base} of 4 boxes drawn`);
  const full = await s.snap();
  for (let i = 1; i <= 2; i++) { await s.page.keyboard.press("Meta+z"); if (!await s.until(state => state.length === base + 4 - i)) throw new Error(`undo ${i} did nothing: ${await s.said()}`); }
  await s.reload();
  if (await s.count() !== base + 2) throw new Error(`reloaded with ${await s.count() - base} boxes instead of 2`);
  await s.said();
  return { base, full };
};
await check(url, "redo-first", async s => {
  const { base, full } = await four(s);
  for (let i = 1; i <= 2; i++) {
    await s.page.keyboard.press("Meta+Shift+z");
    if (!await s.until(state => state.length === base + 2 + i)) return `FAILS: redo ${i} brought nothing back; said: ${await s.said() || "nothing"}`;
  }
  await sleep(1000);
  return text(await s.snap()) === text(full) ? "ok (both came back as they were)" : "FAILS: 4 boxes, but not as they were";
});
await check(url, "edit-between", async s => {
  const { base } = await four(s);
  await s.box(95, 300);
  if (!await s.until(state => state.length === base + 3)) return "FAILS: no box can be drawn after the reload";
  const before = await s.snap();
  await s.said();
  await s.page.keyboard.press("Meta+Shift+z");
  await sleep(4000);
  const said = await s.said(), after = await s.snap();
  if (text(after) !== text(before)) return `FAILS: redo changed the document (${before.length} → ${after.length})`;
  return said ? `ok (said: ${said.slice(0, 120)})` : "FAILS: SILENT";
});
await close();
