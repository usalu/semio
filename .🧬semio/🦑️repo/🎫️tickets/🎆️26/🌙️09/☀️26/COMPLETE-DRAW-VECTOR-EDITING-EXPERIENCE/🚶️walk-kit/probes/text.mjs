/** 🔬️ Where the keys go after a Text tool click. */
export default async (s) => {
  const where = () => s.page.evaluate(() => { const e = document.activeElement; return `${e?.tagName} id=${e?.id} label=${e?.getAttribute("aria-label")} surface=${!!e?.closest('[data-surface-role="editor"]')} fields=${[...document.querySelectorAll("textarea,input,[contenteditable=true]")].filter(x => x.checkVisibility()).map(x => x.id || x.getAttribute("aria-label")).join(",")}`; });
  await s.tool("text", "t"); console.log("after t", await where());
  await s.click([0.4, 0.4]);
  for (const ms of [200, 2000, 6000]) { await new Promise(r => setTimeout(r, ms)); console.log("after click", ms, await where()); }
  await s.page.screenshot({ path: `${s.folder}/clicked.png` });
  await s.page.keyboard.type("abc", { delay: 200 }); await new Promise(r => setTimeout(r, 1500));
  console.log("after type", await where());
  await s.page.screenshot({ path: `${s.folder}/typed.png` });
  await s.page.keyboard.press("Escape"); await new Promise(r => setTimeout(r, 2000));
  const d = await s.doc(); console.log("layers", JSON.stringify(d.layers).slice(0, 600));
};
