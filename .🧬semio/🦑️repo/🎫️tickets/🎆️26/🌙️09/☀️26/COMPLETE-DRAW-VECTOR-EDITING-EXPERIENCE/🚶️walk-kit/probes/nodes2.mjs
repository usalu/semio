/** 🔬️ Path node section and anchor drag, slowly. */
export default async (s, { penPath, nodes, a }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  await s.tool("pen", "p");
  const { anchors, pull, nodeDrag } = s.pen;
  for (const [i, p] of [anchors[0], null, anchors[2], anchors[0]].entries()) { if (i === 1) await s.drag(anchors[1], [anchors[1][0] + pull[0], anchors[1][1] + pull[1]]); else await s.click(p); await sleep(700); }
  const d = await s.doc(); console.log("segments", JSON.stringify(d.layers.map(l => l.segments)));
  await s.pick(d.layers[0].id); await sleep(1500);
  const panel = await s.panel("inspection");
  const dump = async label => console.log(label, await panel.evaluate(p => { const h = p.querySelector('[id*="drawing-inspector.nodes"]'); return h ? h.id + " expanded=" + h.getAttribute("aria-expanded") + " :: " + h.outerHTML.slice(0, 900) : "no nodes"; }));
  for (let i = 0; i < 12; i++) { await panel.hover(); await s.page.mouse.wheel(0, 600); await sleep(300); }
  await sleep(3000); await dump("scrolled"); await s.page.screenshot({ path: `${s.folder}/scrolled.png` });
  console.log("node ids", await panel.locator('[id*="drawing-inspector.node."]').count());
  await s.tool("editNodes", "n"); await sleep(1500);
  console.log("node ids after n", await panel.locator('[id*="drawing-inspector.node."]').count());
  await s.page.screenshot({ path: `${s.folder}/nodes.png` });
  await s.drag(anchors[2], [anchors[2][0] + nodeDrag[0], anchors[2][1] + nodeDrag[1]]); await sleep(2000);
  await s.page.screenshot({ path: `${s.folder}/dragged.png` });
  console.log("dragged", JSON.stringify((await s.doc()).layers.map(l => [l.segments, l.transform])));
};
