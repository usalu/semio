/** 🔬️ Where a selection of two shrinks: the status line's count after every single step (tool change by key and by click, hover, press without moving, move, release), for a lasso, two clicks with Shift, and a second lasso with Shift. */
export default async (s, { a, b, mod }) => {
  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
  await s.shape(a); await s.shape(b);
  await s.counts(2, null);
  const count = () => s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]').textContent({ timeout: 2000 }).then(text => text.match(/(\d+) (?:selected|ausgewählt)/)?.[1] ?? "?", () => "no status");
  const step = async name => { await sleep(3000); console.log(`[steps] ${name}: ${await count()} selected`); };
  const places = document => document.layers.map(layer => `${Math.round(layer.transform.x + (layer.rect?.x ?? 0))},${Math.round(layer.transform.y + (layer.rect?.y ?? 0))}`).join(" ");
  const around = [[0.22, 0.29], [0.8, 0.29], [0.8, 0.62], [0.22, 0.62], [0.22, 0.31]];
  const path = async (points, shift) => {
    const way = await Promise.all(points.map(s.at));
    await s.clear(...way);
    await s.page.mouse.move(...way[0]);
    if (shift) await s.page.keyboard.down("Shift");
    await s.page.mouse.down();
    if (shift) await step("  second lasso with Shift: pressed, not moved");
    for (const point of way.slice(1)) await s.page.mouse.move(...point, { steps: 10 });
    await s.page.mouse.up();
    if (shift) await s.page.keyboard.up("Shift");
  };
  const clear = async () => { await s.key(`${mod}+Shift+a`); await sleep(1500); };
  const lassoTool = async () => { await (await s.button("selectLasso")).click(); await sleep(1500); };
  const pressAndDrag = async label => {
    const first = await s.at([0.375, 0.4]), to = await s.at([0.425, 0.5]), was = places(await s.doc());
    await step(`${label}: after export`);
    await s.page.mouse.move(...first); await step(`${label}: hover over the first`);
    await s.page.mouse.down(); await step(`${label}: pressed on the first, not moved`);
    await s.page.mouse.move(...to, { steps: 12 }); await step(`${label}: moved, still pressed`);
    await s.page.mouse.up(); await step(`${label}: released`);
    console.log(`[steps] ${label}: places ${was} -> ${places(await s.doc())}`);
    await s.key(`${mod}+z`); await sleep(3000);
  };
  for (const way of ["key V", "toolbar click"]) {
    await clear(); await lassoTool(); await path(around); await step(`lasso around two, then ${way}: after the lasso`);
    if (way === "key V") await s.key("v"); else await (await s.button("selectDirect")).click();
    await step(`lasso around two, then ${way}: after the change to Select`);
    await pressAndDrag(`lasso + ${way}`);
  }
  await clear(); await s.tool("selectDirect", "v"); await sleep(1500);
  await s.click([0.375, 0.4]); await step("Shift click: after the first click");
  await s.click([0.625, 0.4], { modifiers: ["Shift"] }); await step("Shift click: after the Shift click");
  await pressAndDrag("Shift click");
  await clear(); await s.tool("selectDirect", "v"); await sleep(1500);
  await s.click([0.375, 0.4]); await s.click([0.625, 0.4], { modifiers: ["Shift"] }); await step("Shift click, only a click on a member: before");
  await s.click([0.375, 0.4]); await step("Shift click, only a click on a member: after the click");
  for (const turn of [1, 2]) {
    await clear(); await lassoTool(); await path(around); await step(`second lasso (try ${turn}): after the first lasso around two`);
    await path([[0.8, 0.29], [0.52, 0.29], [0.52, 0.62], [0.8, 0.62], [0.8, 0.31]], true); await step(`second lasso (try ${turn}): after its release`);
  }
  await clear(); await lassoTool(); await path([[0.22, 0.29], [0.48, 0.29], [0.48, 0.62], [0.22, 0.62], [0.22, 0.31]]); await step("lasso around the first only: after release");
  await path([[0.8, 0.29], [0.52, 0.29], [0.52, 0.62], [0.8, 0.62], [0.8, 0.31]], true); await step("then Shift lasso around the second: after release");
};
