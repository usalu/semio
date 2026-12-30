/** 📋️ Demo House: Duplicate, copy and paste, and Copy to storeys, each twice, then again after a reload, two drawn walls as a control; then a second profile opens the same exported document and duplicates once. Walls counted in the model after every step.
 * usage: BASE=url bun clipboard-twice-1229.mjs  (writes acc1229/clipboard/<port>/log.json) */
import { join } from "node:path";
import { launch, visit, out, save, TAG } from "./lib-1229.mjs";
const folder = out("clipboard", TAG), browser = await launch(), log = [];
const say = (text) => { log.push(text); console.log(text); save(folder, "log.json", log); };
const SOUTH = [180, 592];
let run = await visit(browser, folder), known = new Set();
const walls = async () => { const model = await run.model(); const ids = Object.keys(model.walls); const added = ids.filter((id) => !known.has(id)); known = new Set(ids); return { model, count: ids.length, added }; };
const select = async () => { await run.driver.idle(); await run.page.waitForTimeout(500); await run.page.mouse.click(...SOUTH); await run.page.waitForTimeout(2000); };
const status = () => run.page.evaluate(() => /(\d+) elements · (\d+) selected/.exec(document.body.textContent)?.[0] ?? "");
const said = async () => [...new Set((await run.page.locator('[role="alert"], [data-slot="window-tool-result"]').allInnerTexts()).map((t) => t.replace(/\s+/g, " ").trim()).filter((t) => t && t !== "No problems"))];
const step = async (label, act, { pick = true } = {}) => {
  try {
    if (pick) await select();
    const held = await status(), seen = run.console.length;
    await act(); await run.page.waitForTimeout(4000);
    const words = await said(); await run.shot(label.replace(/\W+/g, "-"));
    const now = await walls();
    say(`${TAG} ${label}: [${held}] walls ${now.count}, new ${JSON.stringify(now.added)}; said ${JSON.stringify(words)}; console ${JSON.stringify(run.console.slice(seen).filter((l) => !/memory/.test(l)).slice(0, 3))}`);
    return now;
  } catch (error) { say(`${TAG} ${label}: stopped ${error.message.split("\n")[0]}`); await run.shot(`${label.replace(/\W+/g, "-")}-stopped`); }
};
const press = (...keys) => async () => { for (const key of keys) { await run.page.keyboard.press(key); await run.page.waitForTimeout(1500); } };
const paste = (x, y) => async () => { await press("ControlOrMeta+c", "ControlOrMeta+v")(); await run.page.mouse.move(x, y, { steps: 4 }); await run.page.mouse.click(x, y); };
const fresh = async () => { await run.close(); run = await visit(browser, folder); known = new Set(); return walls(); };
const control = (label) => step(label, async () => { await run.driver.focus("plan"); await run.driver.arm("w"); for (const [x, y] of [[60, 200], [160, 200], [260, 260]]) { await run.page.mouse.click(x, y); await run.page.waitForTimeout(3000); } await run.shot(label.replace(/\W+/g, "-") + "-armed"); await run.driver.idle(); }, { pick: false });
if (process.argv[2] === "control") {
  await walls();
  await control("fresh control two walls");
  await step("duplicate then", press("ControlOrMeta+d"));
  await control("control two walls after a duplicate");
  await run.page.waitForTimeout(3000); await run.page.reload(); await run.ready(12000); await walls();
  await control("control two walls after reload");
  await browser.close(); process.exit(0);
}
const start = await walls(); say(`${TAG} start: walls ${start.count}`);
save(folder, "base.json", start.model);
await step("duplicate 1", press("ControlOrMeta+d"));
await step("duplicate 2", press("ControlOrMeta+d"));
await step("copy-paste after duplicate", paste(230, 700));
await run.page.waitForTimeout(3000); await run.page.reload(); await run.ready(12000);
say(`${TAG} after reload: walls ${(await walls()).count}`);
await step("after reload duplicate", press("ControlOrMeta+d"));
await step("after reload paste", paste(230, 750));
await step("control draw two walls", async () => { await run.driver.focus("plan"); await run.driver.arm("w"); for (const [x, y] of [[60, 200], [160, 200], [260, 260]]) { await run.page.mouse.click(x, y); await run.page.waitForTimeout(2500); } await run.shot("control-armed"); await run.driver.idle(); }, { pick: false });
say(`${TAG} fresh: walls ${(await fresh()).count}`);
await step("fresh copy-paste 1", paste(230, 700));
await step("fresh copy-paste 2", paste(230, 750));
await step("fresh paste-in-place", press("ControlOrMeta+c", "ControlOrMeta+Shift+v"));
say(`${TAG} fresh: walls ${(await fresh()).count}`);
await step("fresh copy-to-storeys 1", () => run.driver.action("plan", "copyToStoreys", { range: "one" }));
await step("fresh copy-to-storeys 2", () => run.driver.action("plan", "copyToStoreys", { range: "one" }));
await run.close();
const made = {};
for (const profile of ["a", "b"]) {
  run = await visit(browser, folder);
  try {
    await run.importFile(join(folder, "base.json")); await run.page.waitForTimeout(12000);
    known = new Set(Object.keys(start.model.walls));
    made[profile] = (await step(`profile ${profile} duplicate`, press("ControlOrMeta+d")))?.added;
  } catch (error) { say(`profile ${profile} stopped ${error.message.split("\n")[0]}`); }
  await run.close();
}
say(`${TAG} two profiles on the same document made ${JSON.stringify(made)}: ${JSON.stringify(made.a) === JSON.stringify(made.b) ? "SAME ids" : "different ids"}`);
await browser.close();
