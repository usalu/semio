/** 🔬️ A picked text layer's inspector control ids. */
export default async (s) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  await s.tool("text", "t"); await s.click([0.4, 0.4]); await s.typeText("abc"); await s.page.keyboard.press("Escape"); await sleep(2000);
  const text = (await s.doc()).layers.find(l => l.kind === "text"); await s.pick(text.id);
  const panel = await s.panel("inspection"); await panel.hover(); await s.page.mouse.wheel(0, -20000); await sleep(3000);
  console.log("[insp] text", await panel.evaluate(p => [...p.querySelectorAll('[id*="drawing-inspector."]')].map(e => `${e.id}:${e.getAttribute("role") ?? e.tagName}`).filter(id => /text|font|fill\.type|name\.input/i.test(id)).join(" ").slice(0, 1800)));
  await s.page.screenshot({ path: `${s.folder}/text.png` });
};
