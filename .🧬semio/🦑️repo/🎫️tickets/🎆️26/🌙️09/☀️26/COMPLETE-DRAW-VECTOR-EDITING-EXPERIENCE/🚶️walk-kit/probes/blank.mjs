/** 🔬️ Does the chosen example show late? Samples the navbar and banners after choosing Blank Drawing, then draws at once. */
export default async (s, { a }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const t0 = Date.now(), nav = s.page.locator('[id="playground.navbar.fixture"]').first();
  const state = async () => `nav="${(await nav.innerText()).replace(/\s+/g, " ")}" banners="${(await s.page.locator('[role="alert"],[role="status"]').allInnerTexts()).join("|").replace(/\s+/g, " ").slice(0, 120)}"`;
  if (process.env.WAIT) await sleep(Number(process.env.WAIT));
  console.log("[blank] ready", await state());
  await nav.click(); await s.page.getByRole("option", { name: "Blank Drawing", exact: true }).click();
  const chose = Date.now(); console.log(`[blank] chose at +${chose - t0}ms`);
  await s.page.screenshot({ path: `${s.folder}/chose.png` });
  if (process.env.DRAW) { await s.surface.focus(); await s.page.keyboard.press("r"); await s.drag(...a); console.log(`[blank] drew a rectangle ${Date.now() - chose}ms after choosing`, await state()); }
  let last = "";
  for (let i = 0; i < 40; i++) { const now = await state(); if (now !== last) { console.log(`[blank] +${Date.now() - chose}ms ${now}`); last = now; await s.page.screenshot({ path: `${s.folder}/s${i}.png` }); } await sleep(250); }
  const d = await s.doc(); console.log(`[blank] document artboard=${d.artboard?.width} layers=${d.layers.map(l => l.kind).join(",")}`);
};
