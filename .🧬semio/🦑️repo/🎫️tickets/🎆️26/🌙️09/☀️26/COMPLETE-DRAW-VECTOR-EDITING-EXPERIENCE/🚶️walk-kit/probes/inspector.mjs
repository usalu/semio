/** 🔬️ Which inspector rows of a picked rectangle and text exist at each scroll position, with time to settle. */
export default async (s, { a }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const dump = async name => {
    const panel = await s.panel("inspection"); await sleep(3000);
    await panel.hover(); await s.page.mouse.wheel(0, -20000); await sleep(1500);
    for (let turn = 0; turn < 8; turn++) {
      console.log(`[insp] ${name} scroll ${turn}:`, await panel.evaluate(p => [...p.querySelectorAll('[id*="drawing-inspector"][role="treeitem"]')].map(e => e.id.split("drawing-inspector").pop().replace(/^\./, "")).filter(Boolean).join(" ").slice(0, 700)));
      await s.page.screenshot({ path: `${s.folder}/${name}-${turn}.png` });
      await panel.hover(); await s.page.mouse.wheel(0, 500); await sleep(1500);
    }
  };
  const id = await s.shape(a); await s.pick(id); await dump("rect");
};
