await h.start(); await h.sleep(33000);
await page.locator('[id="playground.navbar.fixture"]').click();
await page.getByRole("option", { name: "Articulated figure", exact: true }).click();
await h.sleep(8000);
await h.shot("figure");
return await page.evaluate(() => {
  const box = (e) => { const r = e.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top), Math.round(r.width), Math.round(r.height)]; };
  const bar = document.querySelector('[data-slot="rig-transport"]');
  if (!bar) return "no bar";
  const chain = []; for (let e = bar; e && chain.length < 12; e = e.parentElement) { const s = getComputedStyle(e); chain.push([e.tagName, e.getAttribute("data-slot"), box(e), s.position, s.marginBottom, s.paddingBottom, s.maxHeight, s.getPropertyValue("--window-frame-bottom-clearance"), String(e.className).slice(0, 90)]); }
  const bottom = [...document.querySelectorAll('[data-slot="window-tool-band"],[data-window-frame-chip][data-dock="bottom"],[data-slot="world-render-quality"],[data-gesture-bar]')].map((e) => [e.getAttribute("data-slot"), box(e), e.innerText.slice(0, 30)]);
  return { chain, bottom };
});
