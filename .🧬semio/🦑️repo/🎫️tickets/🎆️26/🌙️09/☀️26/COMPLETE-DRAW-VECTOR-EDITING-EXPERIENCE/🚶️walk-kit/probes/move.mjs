/** 🔬️ Move a rectangle by drag with Marquee Select: before, during, after, three ways of selecting first. */
export default async (s, { a, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), t0 = Date.now();
  const shot = name => s.page.screenshot({ path: `${s.folder}/${name}.png` });
  const status = async () => (await s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]').innerText().catch(() => "?")).replace(/\s+/g, " ");
  const where = async () => all(await s.doc()).map(l => `${Number(l.transform.x).toFixed(1)},${Number(l.transform.y).toFixed(1)} ${l.rect ? Number(l.rect.width).toFixed(1) : ""}x sx=${Number(l.transform.scaleX).toFixed(2)} rot=${Number(l.transform.rotation).toFixed(2)}`).join(" ; ");
  const id = await s.shape(a); console.log("[move] drawn", await where(), "box", JSON.stringify(await s.canvas.boundingBox()));
  const variant = process.env.WAY;
  if (variant === "pick") { await s.pick(id); console.log("[move] picked in the list, status", await status()); }
  await s.tool(process.env.TOOL || "selectMarquee", process.env.KEY || "v"); await sleep(1500);
  console.log("[move] tool chosen, status", await status()); await shot("1-before");
  const centre = await s.at([0.37, 0.4]), target = await s.at([0.47, 0.5]);
  console.log("[move] drag from", centre.map(Math.round), "to", target.map(Math.round), "element at start", await s.page.evaluate(([x, y]) => { const e = document.elementFromPoint(x, y); return `${e?.tagName} ${e?.id} ${e?.closest("[data-surface-role]")?.getAttribute("data-surface-role")}`; }, centre));
  if (variant === "click") { await s.page.mouse.click(...centre); await sleep(1500); console.log("[move] clicked first, status", await status()); }
  await s.page.mouse.move(...centre); await sleep(500); await s.page.mouse.down(); await sleep(500);
  for (let i = 1; i <= 12; i++) { await s.page.mouse.move(centre[0] + (target[0] - centre[0]) * i / 12, centre[1] + (target[1] - centre[1]) * i / 12); await sleep(60); }
  await sleep(800); console.log("[move] during, status", await status()); await shot("2-during");
  await s.page.mouse.up(); await sleep(2500); await shot("3-after");
  console.log("[move] after, status", await status(), "document", await where());
};
