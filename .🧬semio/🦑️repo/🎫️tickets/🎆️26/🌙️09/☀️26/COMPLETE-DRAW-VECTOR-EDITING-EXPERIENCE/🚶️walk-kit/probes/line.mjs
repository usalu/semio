/** 🔬️ Line tool drags that start on empty paper, on a shape, and near the handles of the selected shape: is a line born each time? */
export default async (s, { a, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const gesture = async (from, to) => { const p = await s.at(from), q = await s.at(to); await s.page.mouse.move(...p); await s.page.mouse.down(); await s.page.mouse.move(...q, { steps: 8 }); await s.page.mouse.up(); };
  const rect = await s.shape(a);
  for (const [label, from, to] of [["empty paper", [0.6, 0.2], [0.7, 0.3]], ["inside the selected shape", [0.36, 0.38], [0.6, 0.5]], ["on a corner handle", [0.45, 0.5], [0.62, 0.6]], ["on the right edge handle", [0.45, 0.4], [0.65, 0.4]], ["just outside a corner", [0.46, 0.52], [0.66, 0.66]]]) {
    await s.pick(rect); await sleep(1000); await s.tool("selectDirect", "v"); await sleep(500); await s.tool("shapeLine", "l"); await sleep(1000);
    const before = await s.doc(); await s.shut(); await gesture(from, to); await sleep(2500);
    const after = await s.doc(); await s.shut();
    const moved = JSON.stringify(all(before).find(l => l.id === rect)) !== JSON.stringify(all(after).find(l => l.id === rect));
    console.log(`[line] ${label}: layers ${all(before).length} -> ${all(after).length}${moved ? ", the rectangle changed instead" : ""}`);
    await s.page.screenshot({ path: `${s.folder}/${label.replace(/\W+/g, "-")}.png` });
  }
};
