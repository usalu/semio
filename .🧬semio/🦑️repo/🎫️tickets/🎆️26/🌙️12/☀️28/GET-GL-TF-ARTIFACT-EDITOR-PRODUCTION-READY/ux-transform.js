const c = await h.canvas().boundingBox();
await page.mouse.click(c.x + c.width / 2, c.y + c.height * 0.45);
await h.sleep(2500);
await h.shot("figure-selected");
return await page.evaluate(() => {
  const box = (e) => { const r = e.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top), Math.round(r.width), Math.round(r.height)]; };
  const t = [...document.querySelectorAll("button,div,span")].find((e) => e.childElementCount <= 2 && e.textContent.trim() === "Transform" && e.getBoundingClientRect().top > 600);
  const chain = []; for (let e = t; e && chain.length < 12; e = e.parentElement) { const s = getComputedStyle(e); chain.push([e.tagName, e.getAttribute("data-slot"), box(e), s.position, s.bottom, s.zIndex, String(e.className).slice(0, 110)]); }
  return chain;
});
