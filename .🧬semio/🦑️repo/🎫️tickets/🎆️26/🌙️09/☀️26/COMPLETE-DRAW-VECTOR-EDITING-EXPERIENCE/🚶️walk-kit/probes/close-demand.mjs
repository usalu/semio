/** 🔁️ The close-demand evidence on a fresh build: pen path, pick its row, scroll the inspector, Edit Nodes, canvas input, `SEMIO_ROUNDS` times; `SEMIO_MINUTES` instead keeps drawing that long. */
import assert from "node:assert/strict";
export default async (s, { penPath }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const minutes = Number(process.env.SEMIO_MINUTES ?? 0), rounds = Number(process.env.SEMIO_ROUNDS ?? 20), end = Date.now() + minutes * 60_000;
  const { anchors, pull, nodeDrag } = s.pen;
  const trapped = () => { const trap = s.consoleErrors.find(text => /actor-trapped|WorkLimit/.test(text)); assert(!trap, trap); };
  await sleep(2000);
  for (let round = 1; minutes ? Date.now() < end : round <= rounds; round++) {
    const shift = [(round % 5) * 6, (round % 4) * 6], at = p => [p[0] + shift[0], p[1] + shift[1]];
    const before = (await s.doc()).layers.length;
    let layers = [];
    for (let attempt = 0; attempt < 3 && layers.length <= before; attempt++) {
      await s.tool("pen", "p"); await sleep(700);
      await s.click(at(anchors[0])); await sleep(700);
      await s.drag(at(anchors[1]), at([anchors[1][0] + pull[0], anchors[1][1] + pull[1]])); await sleep(700);
      await s.click(at(anchors[2])); await sleep(700);
      await s.click(at(anchors[0])); await sleep(1000);
      layers = (await s.doc()).layers;
      trapped();
    }
    assert(layers.length > before, `round ${round}: the pen made no path in 3 attempts`);
    await s.pick(layers.at(-1).id); await sleep(700);
    const panel = await s.panel("inspection");
    for (let i = 0; i < 12; i++) { await panel.hover(); await s.page.mouse.wheel(0, 600); await sleep(150); }
    await s.tool("editNodes", "n"); await sleep(700);
    await s.drag(at(anchors[2]), at([anchors[2][0] + nodeDrag[0], anchors[2][1] + nodeDrag[1]])); await sleep(700);
    trapped();
    console.log("[close-demand] round", round, "layers", (await s.doc()).layers.length);
  }
};
