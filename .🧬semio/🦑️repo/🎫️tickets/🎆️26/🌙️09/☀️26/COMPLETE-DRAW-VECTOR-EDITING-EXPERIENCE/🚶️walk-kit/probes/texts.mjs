/** 🔤️ Five texts one after the other as a person types them, on empty paper, with a shape selected before the first: which arrive, and where the lost ones went. */
export default async (s, { a, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  for (const panel of ["artifact", "inspection"]) await s.page.locator(`button[id="framework.panel.${panel}"]`).first().click();
  await s.tool("shapeRect", "r"); await s.drag([0.25, 0.7], [0.4, 0.85]); await sleep(1500);
  for (let i = 1; i <= 5; i++) {
    await s.surface.focus(); await s.page.keyboard.press("t"); await sleep(400);
    await s.click([0.55, 0.1 + i * 0.1]); await sleep(1500);
    const focus = await s.page.evaluate(() => `${document.activeElement?.tagName} ${document.activeElement?.getAttribute("aria-label")}`);
    await s.page.keyboard.type(`Notiz ${i}`, { delay: 60 }); await s.page.keyboard.press("Escape"); await sleep(1200);
    console.log(`[texts] ${i}: after the click focus was ${focus}; search says "${await s.page.evaluate(() => [...document.querySelectorAll('input[id*="engagement"]')].map(e => e.value).join("/"))}"`);
    await s.page.screenshot({ path: `${s.folder}/text-${i}.png` });
  }
  const d = await s.doc(); console.log(`[texts] document: ${all(d).filter(l => l.kind === "text").map(l => l.content).join(" | ")}`);
};
