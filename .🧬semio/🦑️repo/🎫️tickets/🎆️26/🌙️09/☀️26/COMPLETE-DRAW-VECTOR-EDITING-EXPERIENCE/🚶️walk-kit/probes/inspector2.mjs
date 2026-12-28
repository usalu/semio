/** 🔬️ Control ids of the Fill row and of a text layer's inspector rows. */
export default async (s, { a, mod }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const ids = async name => { const panel = await s.panel("inspection"); await panel.hover(); await s.page.mouse.wheel(0, -20000); await sleep(3000); console.log(`[insp] ${name}`, await panel.evaluate(p => [...p.querySelectorAll('[id*="drawing-inspector."]')].map(e => `${e.id.split("drawing-inspector.").pop()}:${e.getAttribute("role") ?? e.tagName}`).join(" ").slice(0, 1800))); await s.page.screenshot({ path: `${s.folder}/${name}.png` }); };
  const rect = await s.shape(a); await s.pick(rect); await ids("rect");
  await s.pick(rect); await s.key("Delete");
  await s.tool("text", "t"); await s.click([0.4, 0.4]); await s.typeText("abc"); await s.page.keyboard.press("Escape"); await sleep(2000);
  const text = (await s.doc()).layers[0]; await s.pick(text.id); await ids("text");
};
