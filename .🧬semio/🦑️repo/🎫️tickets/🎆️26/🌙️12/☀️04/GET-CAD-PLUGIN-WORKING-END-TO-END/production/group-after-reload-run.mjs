/** 🫂 Three boxes, some drawn before and some after a reload, grouped and moved with one arrow key: which of them were selected, grouped and moved. usage: group-after-reload-run.mjs <url> */
import { close, session, shape, sleep } from "./checks-lib.mjs";
const url = process.argv[2];
const spots = [[70, 320], [150, 335], [225, 320]];
for (const [name, before] of [["all three before the reload", 3], ["two before, one after", 2], ["no reload", 0]]) {
  const s = await session(url); const { page } = s; await s.open();
  const known = new Set((await s.snap()).map(o => o.id)); const mine = async () => (await s.snap()).filter(o => !known.has(o.id));
  for (let i = 0; i < 3; i++) { if (i === before && before) await s.reload(); const n = await s.count(); await s.settle(); await s.box(...spots[i]); if (!await s.until(l => l.length === n + 1)) console.log("  box", i, "not made"); }
  if (before === 3) await s.reload();
  const boxes = await mine(); await s.settle();
  const under = async (x, y) => { await page.mouse.move(x, y); await sleep(350); return page.evaluate(sel => JSON.parse(document.querySelector(sel).dataset.selectionJson ?? "{}").hoverTarget?.id ?? null, shape); };
  const found = new Map();
  for (let y = 262; y < 372 && found.size < boxes.length; y += 14) for (let x = 50; x < 640 && found.size < boxes.length; x += 14) { const id = await under(x, y); if (id && !found.has(id) && boxes.some(b => b.id === id) && await under(x + 3, y + 3) === id) found.set(id, [x + 3, y + 3]); }
  const at = boxes.map(b => found.get(b.id) ?? null);
  console.log("##", name, "| boxes", boxes.length, "| found at", JSON.stringify(at));
  if (at.some(p => !p)) { await s.close(); continue; }
  await page.mouse.click(660, 300); await sleep(500);
  await page.mouse.click(...at[0]); await sleep(700); await page.keyboard.down("Shift"); for (const p of at.slice(1)) { await page.mouse.click(...p); await sleep(700); } await page.keyboard.up("Shift");
  const index = ids => ids.map(id => boxes.findIndex(b => b.id === id)).join();
  console.log("  selected with Shift:", index(await s.selected()));
  await page.keyboard.press("Meta+g"); await sleep(2000); console.log("  after grouping, selected:", index(await s.selected()), "| said:", (await s.said()).slice(0, 120));
  await page.mouse.click(660, 300); await sleep(700); await page.mouse.click(...at[0]); await sleep(1200); console.log("  one click on the first selects:", index(await s.selected()));
  const from = await mine(); await page.keyboard.press("ArrowRight"); await sleep(2500); const to = await mine();
  console.log("  moved:", to.map((b, i) => JSON.stringify(b.position) !== JSON.stringify(from.find(f => f.id === b.id)?.position) ? i : "-").join());
  await page.keyboard.press("Meta+z"); await sleep(2500); const back = await mine(); console.log("  one undo puts all back:", back.every(b => JSON.stringify(b.position) === JSON.stringify(from.find(f => f.id === b.id)?.position)), "| stopped:", await s.stopped());
  await s.close();
}
await close();
