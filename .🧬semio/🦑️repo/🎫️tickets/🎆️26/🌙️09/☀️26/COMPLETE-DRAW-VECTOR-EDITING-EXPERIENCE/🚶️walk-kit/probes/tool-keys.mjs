/** 🔬️ With each drawing tool still chosen after its shape: does an arrow key move the new shape, and does Delete remove it? Judged by the export. */
export default async (s, { a }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const stroke = async () => { await s.page.mouse.move(...await s.at(a[0])); await s.page.mouse.down(); for (let t = 1; t <= 12; t++) await s.page.mouse.move(...await s.at([a[0][0] + (a[1][0] - a[0][0]) * t / 12, a[0][1] + 0.05 * Math.sin(t)])); await s.page.mouse.up(); };
  const shape = () => s.drag(...a);
  const ways = { shapeRect: shape, shapeRoundedRect: shape, shapeEllipse: shape, shapeLine: shape, shapeRegularPolygon: shape, shapeStar: shape, shapeArc: shape, shapeSpiral: shape, pencil: stroke, brush: stroke,
    pen: async () => { await s.click([0.3, 0.3]); await s.click([0.5, 0.3]); await s.key("Enter"); },
    shapePolygon: async () => { for (const point of [[0.3, 0.3], [0.5, 0.3], [0.4, 0.5]]) await s.click(point); await s.key("Enter"); },
    text: async () => { await s.click([0.4, 0.4]); await s.typeText("ab"); await s.key("Escape"); } };
  for (const [tool, draw] of Object.entries(ways)) {
    try {
      await s.goto(); await s.blank(); await (await s.button(tool)).click(); await sleep(500);
      await draw(); await sleep(3000);
      const made = await s.doc();
      if (made.layers.length !== 1) { console.log(`[keys] ${tool}: drew ${made.layers.length} layers`); continue; }
      await s.key("ArrowRight"); await sleep(3000);
      const moved = JSON.stringify((await s.doc()).layers[0]) !== JSON.stringify(made.layers[0]);
      await s.key("Delete"); await sleep(3000);
      console.log(`[keys] ${tool}: arrow ${moved ? "moves" : "DOES NOTHING"}, delete ${(await s.doc()).layers.length === 0 ? "removes" : "DOES NOTHING"}`);
    } catch (error) { console.log(`[keys] ${tool}: probe stopped: ${String(error.message).split("\n")[0]}`); }
  }
};
