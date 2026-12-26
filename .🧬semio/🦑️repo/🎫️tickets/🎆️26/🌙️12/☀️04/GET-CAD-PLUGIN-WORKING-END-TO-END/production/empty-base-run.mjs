/** 📐️ The clicks whose second corner snapped onto the first one's line and left a box without a base (found on v16c). usage: empty-base-run.mjs <url> */
import { close, session, sleep } from "./checks-lib.mjs";
const s = await session(process.argv[2]);
await s.open();
for (const [name, points] of [["the clicks that failed", [[230, 168], [290, 184], [290, 138]]], ["the same point twice", [[120, 330], [120, 330], [175, 352], [175, 290]]]]) {
  await s.settle(); const n = await s.count(); await s.page.keyboard.press("Shift+B"); await sleep(500);
  for (const [x, y] of points) { await s.click(x, y); await sleep(500); console.log(`  ${x},${y}: step "${(await s.step()).replace(/\s+/g, " ").slice(0, 160)}"`); }
  const made = !!await s.until(list => list.length === n + 1); console.log(name, "- box made:", made);
  if (made) { await s.settle(); await s.page.keyboard.press("Meta+z"); console.log("  one undo removes it:", !!await s.until(list => list.length === n)); }
}
console.log("stopped:", await s.stopped()); await close();
