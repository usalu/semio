/** 🔬️ Keyboard drawing step by step: focus and pixels after each key. */
export default async (s) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const focus = () => s.page.evaluate(() => { const e = document.activeElement; return `${e?.tagName}:${e?.getAttribute("aria-label")} ${e?.id}`; });
  const said = async () => (await s.page.locator('[role="status"],[role="alert"]').allInnerTexts()).join("|").replace(/\s+/g, " ").slice(0, 200);
  await s.key("r"); await sleep(2000); console.log("[keys] r ->", await focus(), "|", await said());
  let i = 0;
  for (const key of ["ArrowLeft", "Shift+ArrowLeft", "Shift+ArrowUp", "Enter", "Shift+ArrowRight", "Shift+ArrowRight", "Shift+ArrowDown", "Shift+ArrowDown", "Enter", "Escape"]) {
    await s.page.keyboard.press(key); await sleep(1000); console.log(`[keys] ${key} ->`, await focus(), "|", await said());
    if (key === "Enter" || i === 1) await s.page.screenshot({ path: `${s.folder}/k${i}.png` }); i++;
  }
  const d = await s.doc(); console.log("[keys] layers", d.layers.map(l => l.kind).join(","));
};
