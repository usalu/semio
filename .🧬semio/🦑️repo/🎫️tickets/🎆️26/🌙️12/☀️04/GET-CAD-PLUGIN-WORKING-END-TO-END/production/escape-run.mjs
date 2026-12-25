/** ⎋️ Escape: in a started tool it ends the tool and keeps selection and objects; without a tool it clears the selection; in an inspector text field it drops the typed text only.
 * usage: escape-run.mjs <url>   ONLY/SKIP=tool,selection,field-label,field-width; SHOT=<prefix> */
import { check, close, sleep, text } from "./checks-lib.mjs";

const url = process.argv[2];
const A = [95, 320];
const selectedBox = async s => {
  await s.open();
  await s.box(...A);
  await s.settle(); await s.click(20, 250); await s.click(...A); await sleep(800);
  const selection = await s.selected();
  if (selection.length !== 1) throw new Error(`clicking the box selected ${selection.length}`);
  return { selection, objects: await s.snap() };
};
const kept = async (s, was, selection = was.selection) => {
  const now = await s.selected(), objects = await s.snap();
  return [text(objects) !== text(was.objects) && `objects changed (${was.objects.length} → ${objects.length})`, text(now) !== text(selection) && `selection ${selection.length} → ${now.length}`].filter(Boolean);
};
await check(url, "tool", async s => {
  const was = await selectedBox(s);
  await s.page.keyboard.press("Shift+B"); await sleep(800);
  const held = await s.selected();
  await s.click(215, 385);
  if (await s.step() === "-") return "NOT POSSIBLE: no box step is shown after the first click";
  await s.page.keyboard.press("Escape"); await sleep(1500);
  const problems = await kept(s, was);
  if (await s.step() !== "-") problems.push(`the tool is still open: ${await s.step()}`);
  return problems.length ? `FAILS: ${problems.join("; ")} (selection after Shift+B: ${held.length})` : "ok";
});
await check(url, "selection", async s => {
  const was = await selectedBox(s);
  await s.page.keyboard.press("Escape"); await sleep(1500);
  const problems = await kept(s, was, []);
  return problems.length ? `FAILS: ${problems.join("; ")}` : "ok";
});
for (const [name, id, typed] of [["field-label", ".object.label", "Dropped"], ["field-width", ".shape.width", "7.5"]]) await check(url, name, async s => {
  const was = await selectedBox(s);
  await s.inspect();
  const input = s.page.locator(`input[id$="${id}.input"]`).first();
  const shown = await input.inputValue();
  await input.click(); await input.fill(typed); await input.press("Escape"); await sleep(1200);
  const after = await input.inputValue().catch(() => "(the field is gone)");
  const problems = await kept(s, was);
  if (after !== shown) problems.push(`the field shows "${after}" instead of "${shown}"`);
  await s.page.mouse.click(700, 14); await sleep(1500);
  problems.push(...(await kept(s, was)).map(p => "after leaving the field: " + p));
  return problems.length ? `FAILS: ${problems.join("; ")}` : "ok";
});
await close();
