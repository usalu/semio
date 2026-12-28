/** 🔬️ Lost or turned into something else? Ten rectangles `GAP` ms apart (default 500), series `SERIES`: `free` places,
 * `on` starts on earlier shapes, `near` starts beside the previous end, `fill` draws 65 shapes back to back first and then
 * ten at the places the rectangle series used. `series` replays that whole series (5, 10, 30 back to back, 5 and 10 at
 * 200 ms, 5 and 10 at 500 ms) and names every gesture without a layer of its own. Records per gesture the armed tool, the element
 * hit and the status, then fits every layer of the final document to the gesture that drew it. */
export default async (s, { all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), gap = Number(process.env.GAP ?? 500), series = process.env.SERIES ?? "free";
  const read = () => s.page.evaluate(() => ({ tool: [...document.querySelectorAll('[id*="utilityBar"] [aria-pressed="true"], [id*="utilityBar"] [data-state="on"]')].map(e => e.textContent.trim()).join("+"), status: document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent ?? "?" }));
  await s.tool("shapeRect", "r");
  const keep = s.page.getByRole("checkbox", { name: /Keep Tool Active/ }).or(s.page.getByRole("switch", { name: /Keep Tool Active/ })).first();
  if (await keep.count()) await keep.click(); else console.log("[gestures] no Keep Tool Active control found");
  await sleep(1500);
  const free = i => [[0.22 + 0.075 * (i % 5), 0.2 + 0.2 * Math.floor(i / 5)], [0.26 + 0.075 * (i % 5), 0.28 + 0.2 * Math.floor(i / 5)]];
  const cells = Array.from({ length: 10 }, (_, i) => series === "on" && i >= 3 ? [[free(i % 3)[0][0] + 0.015, free(i % 3)[0][1] + 0.02], [free(i)[1][0], free(i)[1][1]]]
    : series === "near" && i > 0 ? [[free(i - 1)[1][0] + 0.004, free(i - 1)[1][1] + 0.004], [free(i - 1)[1][0] + 0.04, free(i - 1)[1][1] + 0.08]] : free(i));
  const slot = i => [[0.24 + 0.07 * (i % 10), 0.12 + 0.11 * (Math.floor(i / 10) % 7)], [0.28 + 0.07 * (i % 10), 0.18 + 0.11 * (Math.floor(i / 10) % 7)]];
  if (series === "fill") {
    for (let i = 0; i < 65; i++) { const [from, to] = slot(i); await s.page.mouse.move(...await s.at(from)); await s.page.mouse.down(); await s.page.mouse.move(...await s.at(to), { steps: 4 }); await s.page.mouse.up(); }
    await sleep(45000);
    cells.splice(0, cells.length, ...Array.from({ length: 10 }, (_, i) => slot(65 + i)));
  }
  if (series === "series") {
    const made = [];
    for (const [count, pause] of [[5, 0], [10, 0], [30, 0], [5, 200], [10, 200], [5, 500], [10, 500]]) {
      for (let i = 0; i < count; i++) {
        const [from, to] = slot(made.length), a = await s.at(from), b = await s.at(to);
        const armed = (await read()).tool;
        await s.page.mouse.move(...a); await s.page.mouse.down(); await s.page.mouse.move(...b, { steps: 4 }); await s.page.mouse.up();
        made.push({ a, b, armed, pause });
        if (pause) await sleep(pause);
      }
      await sleep(8000);
    }
    await sleep(20000);
    const layers = all(await s.doc()).filter(l => l.rect), first = layers[0].rect, scale = first.width / (made[0].b[0] - made[0].a[0]);
    const origin = g => [first.x + (g.a[0] - made[0].a[0]) * scale, first.y + (g.a[1] - made[0].a[1]) * scale];
    const free = [...layers];
    const lost = made.flatMap((g, index) => { const [x, y] = origin(g), at = free.findIndex(l => Math.hypot(l.rect.x - x, l.rect.y - y) < 12); if (at < 0) return [`${index}(gap ${g.pause}, ${g.armed}, from ${g.a.map(Math.round)})`]; free.splice(at, 1); return []; });
    console.log(`[gestures] series: ${layers.length} layers for ${made.length} gestures; without a layer: ${lost.join(" ") || "none"}; layers without a gesture: ${free.map(l => [l.rect.x, l.rect.y, l.rect.width, l.rect.height].map(v => v.toFixed(0)).join(",")).join(" ") || "none"}`);
    await s.page.screenshot({ path: `${s.folder}/series.png` });
    return;
  }
  const seen = [];
  for (const [index, [from, to]] of cells.entries()) {
    const a = await s.at(from), b = await s.at(to), before = await read();
    const hit = await s.page.evaluate(([x, y]) => { const e = document.elementFromPoint(x, y); return e ? `${e.tagName}${e.getAttribute("class")?.includes("cursor-") ? "." + e.getAttribute("class") : ""}` : "?"; }, a);
    await s.page.mouse.move(...a); await s.page.mouse.down(); await s.page.mouse.move(...b, { steps: 4 }); await s.page.mouse.up();
    seen.push({ index, a, b, hit, tool: before.tool, status: before.status });
    await sleep(gap);
  }
  await sleep(20000);
  const layers = all(await s.doc()).filter(l => l.kind !== "group");
  for (const g of seen) console.log(`[gestures] ${series} ${g.index} tool=${g.tool} hit=${g.hit} status="${g.status}" from=${g.a.map(Math.round)} to=${g.b.map(Math.round)}`);
  const size = l => [Number(l.rect?.width ?? NaN), Number(l.rect?.height ?? NaN)];
  for (const l of series === "fill" ? layers.slice(-12) : layers) console.log(`[gestures] layer ${l.name ?? l.id} x=${Number(l.transform.x).toFixed(1)} y=${Number(l.transform.y).toFixed(1)} rect=${l.rect ? [l.rect.x, l.rect.y, ...size(l)].map(v => Number(v).toFixed(1)).join(",") : "-"} scale=${Number(l.transform.scaleX).toFixed(2)},${Number(l.transform.scaleY).toFixed(2)} rot=${Number(l.transform.rotation).toFixed(2)}`);
  console.log(`[gestures] ${series} gap=${gap}: ${layers.length} layers for ${cells.length + (series === "fill" ? 65 : 0)} gestures (plus the document's own); transformed ${layers.filter(l => Number(l.transform.scaleX) !== 1 || Number(l.transform.scaleY) !== 1 || Number(l.transform.rotation) !== 0).length}`);
  await s.page.screenshot({ path: `${s.folder}/${series}.png` });
};
