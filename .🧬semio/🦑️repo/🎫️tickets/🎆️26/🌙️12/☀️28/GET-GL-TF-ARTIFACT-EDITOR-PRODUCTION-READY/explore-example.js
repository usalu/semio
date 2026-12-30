const pick = async (label, name) => {
  await page.locator('[id="playground.navbar.fixture"]').click().catch(async()=>{});
  const opt = page.getByRole("option", { name: label, exact: true });
  if (!(await opt.isVisible().catch(()=>false))) await page.locator('[id="playground.navbar.fixture"]').click();
  const t = Date.now(); await opt.click();
  await h.sleep(300); await h.shot(name+"-300ms");
  let prev = null, stable = 0, first = null, visibleAt = null; 
  while (Date.now()-t < 40000) {
    const c = h.canvas(); if (await c.count()) { if (!first) first = Date.now()-t; const b = await c.screenshot(); if (prev && b.equals(prev)) { if (++stable >= 3) break; } else { stable = 0; visibleAt = Date.now()-t; } prev = b; }
    await h.sleep(300);
  }
  await h.shot(name);
  return { label, canvasMs: first, lastChangeMs: visibleAt };
};
