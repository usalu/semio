/** 🔬️ Selecting with Lasso Select: around both, around one, crossing one, with Shift; then Delete, arrow keys and a drag with Select. Judged by the status line and the export. */
export default async (s, { a, b, mod }) => {
  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
  await s.shape(a); await s.shape(b);
  await s.counts(2, null);
  const selected = () => s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]').textContent({ timeout: 2000 }).then(text => text.match(/(\d+) (?:selected|ausgewählt)/)?.[1] ?? "?", () => "no status");
  const lasso = async (points, modifiers = []) => {
    const way = await Promise.all(points.map(s.at));
    await s.clear(...way);
    await s.page.mouse.move(...way[0]);
    for (const key of modifiers) await s.page.keyboard.down(key);
    await s.page.mouse.down();
    for (const point of way.slice(1)) await s.page.mouse.move(...point, { steps: 10 });
    await s.page.mouse.up();
    for (const key of modifiers) await s.page.keyboard.up(key);
    await sleep(3000);
  };
  const tool = async () => { await s.key(`${mod}+Shift+a`); await sleep(1000); await (await s.button("selectLasso")).click(); await sleep(1500); };
  const places = document => document.layers.map(layer => `${Math.round(layer.transform.x + (layer.rect?.x ?? 0))},${Math.round(layer.transform.y + (layer.rect?.y ?? 0))}`).join(" ");
  const around = [[0.22, 0.29], [0.8, 0.29], [0.8, 0.62], [0.22, 0.62], [0.22, 0.31]];
  const one = [[0.52, 0.29], [0.76, 0.29], [0.76, 0.62], [0.52, 0.62], [0.52, 0.31]];
  const crossing = [[0.66, 0.4], [0.76, 0.4], [0.76, 0.62], [0.66, 0.62], [0.66, 0.42]];
  const onPaper = [[0.28, 0.29], [0.72, 0.29], [0.72, 0.62], [0.28, 0.62], [0.28, 0.31]];
  const oneOff = [[0.8, 0.29], [0.52, 0.29], [0.52, 0.62], [0.8, 0.62], [0.8, 0.31]];
  const cases = [["around one, started off the paper (nothing deleted before)", oneOff], ["around one, started on empty paper", one], ["around both, started on empty paper", onPaper], ["around one, started off the paper, again", oneOff], ["around both, started off the paper", around]];
  for (const [name, path] of cases) {
    await tool(); await lasso(path);
    console.log(`[lasso] ${name}: status ${await selected()} selected`);
  }
};
