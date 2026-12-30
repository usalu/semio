import { open, sleep, settled, example } from "./hlib.mjs";
const [norm, sample] = process.argv.slice(2);
const spec = { din16798: ["norm-inputs.envelopeN50HInv", i => (1.5 + i / 100).toFixed(2), "Change envelope air change rate n50"], en1996: ["elevation.field.walls[id=wall-north].lengthM", i => String(5000 + i)] }[norm];
const { browser, page, errors } = await open(norm);
if (sample) console.log("load example", sample, await example(page, sample), "ms");
const field = page.locator(`[data-surface-window-id] [role=treeitem][id*="${spec[0]}"] input`).first();
const history = () => page.getByText("History", { exact: true }).last().click({ force: true });
const commands = () => page.evaluate(() => [...document.querySelectorAll('[role=treeitem][id*="framework.history.entry."]')].map(e => e.textContent));
let made = 0, label = spec[2];
for (const total of (process.argv[4] ?? "1,5,10,20").split(",").map(Number)) {
  const times = [];
  while (made < total) { made++; times.push(await settled(page, async () => { await field.fill(spec[1](made)); await field.press("Enter"); })); }
  const out = { total, medianEdit: [...times].sort((a, b) => a - b)[times.length >> 1], open: await settled(page, history) };
  label ??= (await commands()).find(t => !/Panel|Window|Load example/.test(t));
  const entry = page.getByText(label, { exact: true }).last();
  await entry.click({ timeout: 8000 }).catch(() => {}); await sleep(1500);
  let edit = page.getByText("Edit", { exact: true }).last();
  if (!await edit.isVisible().catch(() => false)) { await entry.click({ timeout: 8000 }).catch(() => {}); await sleep(1500); }
  let t = Date.now(); await edit.click({ timeout: 8000 }).catch(e => console.log("no edit", e.message.slice(0, 90))); await page.getByText("Accept draft", { exact: true }).waitFor({ timeout: 60000 }); out.jump = Date.now() - t;
  out.atStep = await field.inputValue().catch(() => "?");
  const draft = page.locator('[id*="framework.panel.history"] input:not([placeholder])').first();
  out.draftValue = await draft.inputValue().catch(() => "none");
  if (out.draftValue !== "none") out.draft = await settled(page, async () => { await draft.fill(spec[1](900 + total)); await draft.press("Enter"); });
  out.accept = await settled(page, () => page.getByText("Accept draft", { exact: true }).click({ timeout: 8000 }).catch(e => console.log("no accept", e.message.slice(0, 90))), 3000);
  out.afterAccept = await field.inputValue().catch(() => "?");
  if (await page.getByText("Exit history editing", { exact: true }).isVisible().catch(() => false)) { await page.screenshot({ path: `ht-${norm}-${total}.png` }); out.exit = await settled(page, () => page.getByText("Exit history editing", { exact: true }).click()); out.afterExit = await field.inputValue().catch(() => "?"); }
  const act = id => settled(page, () => page.locator(`[id$="framework.history.${id}"]`).first().click({ timeout: 8000 }).catch(() => console.log("no", id)));
  out.undo = await act("undo"); out.valueAfterUndo = await field.inputValue().catch(() => "?");
  out.redo = await act("redo"); out.valueAfterRedo = await field.inputValue().catch(() => "?");
  console.log(JSON.stringify(out));
  await history(); await sleep(2000);
}
console.log("errors", errors.slice(0, 5));
await browser.close();
