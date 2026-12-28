/** 🪜️ No point is lost under the tool prompt: boxes near the bottom (all three clicks where the strip is), near the top and over objects, at each click
 * spacing; then a circle, a line, a wall and a fillet with clicks on the strip's place. usage: strip-accept-run.mjs <url> [boxes] [spacings,] */
import { check, close, sleep, text } from "./checks-lib.mjs";

const [url, boxes = "30", spacings = "300,450,600,900,1500"] = process.argv.slice(2);
/** The three clicks of a box; the prompt strip lies over y 363–413 of the Shape window. */
const places = {
  bottom: k => { const x = 60 + (k % 5) * 30, y = 382 + (k % 3) * 8; return [[x, y], [x + 70, y + 14], [x + 70, y - 14]]; },
  top: k => { const x = 70 + (k % 5) * 40, y = 160 + (k % 3) * 8; return [[x, y], [x + 60, y + 16], [x + 60, y - 30]]; },
  objects: k => { const x = 220 + (k % 5) * 25, y = 260 + (k % 3) * 10; return [[x, y], [x + 60, y + 24], [x + 60, y - 40]]; },
};
const click = async (s, at, rest) => { await s.page.mouse.move(...at); await sleep(rest); await s.page.mouse.down(); await sleep(20); await s.page.mouse.up(); await sleep(rest); };
for (const rest of spacings.split(",").map(Number)) for (const [place, of] of Object.entries(places)) await check(url, `box ${place} ${rest} ms`, async s => {
  await s.open();
  const lost = [];
  let flat = 0;
  for (let k = 0; k < Number(boxes); k++) {
    const count = await s.count();
    await s.page.keyboard.press("Shift+B"); await sleep(800);
    for (const at of of(k)) await click(s, at, rest);
    if (!await s.until(state => state.length === count + 1, 15000)) {
      /* a second corner that snaps onto the first leaves no base: not a lost point */
      if (await s.page.evaluate(() => /Base area: 0\.00 /.test(document.querySelector("#cad-play-shape").innerText))) flat++; else lost.push(`#${k} at ${text(of(k))}: ${await s.step()}; ${(await s.said()).slice(-120)}`); await s.settle(); }
    else { await s.page.keyboard.press("Meta+z"); await s.until(state => state.length === count, 10000); }
  }
  lost.slice(0, 3).forEach(line => console.log("  ", line));
  const snapped = flat ? `; ${flat} with a base the snap left without area` : "";
  return lost.length ? `FAILS: ${lost.length} of ${boxes} lost${snapped}` : `ok (${boxes - flat} of ${boxes} created${snapped})`;
});
/** Tools whose later points lie where the strip is. */
for (const [name, start, clicks, grows] of [["circle", "Shift+C", [[120, 388], [190, 396]], 1], ["line", "Shift+L", [[90, 386], [220, 398]], 1], ["wall", "wall", [[90, 386], [220, 398], [260, 390]], 1]]) await check(url, `${name} on the strip`, async s => {
  await s.open();
  const count = await s.count();
  if (start.startsWith("Shift")) await s.page.keyboard.press(start); else await s.interaction(start);
  await sleep(800);
  for (const at of clicks) await click(s, at, 600);
  if (name === "wall") await s.page.keyboard.press("Enter");
  return await s.until(state => state.length >= count + grows, 15000) ? "ok" : `FAILS: nothing made; ${await s.step()}; ${(await s.said()).slice(-160)}`;
});
await check(url, "fillet on the strip", async s => {
  await s.open();
  await s.box(95, 340); await s.settle();
  const before = await s.snap();
  await s.interaction("fillet"); await s.click(95, 320); await s.page.keyboard.press("Enter"); await sleep(900);
  await click(s, [150, 392], 600); await sleep(600);
  if (await s.step() !== "-") await s.page.keyboard.press("Enter");
  return await s.until(state => JSON.stringify(state) !== JSON.stringify(before), 15000) ? "ok (the click on the strip's place set the radius)" : `FAILS: no change; ${await s.step()}; ${(await s.said()).slice(-160)}`;
});
await close();
