const c = await h.canvas().boundingBox();
const out = [];
await page.mouse.click(c.x + 20, c.y + 100); await h.sleep(1500);
for (const [label, from] of [["inactive window", "Source"], ["active window", null]]) {
  if (from) { await page.getByText(from, { exact: true }).first().click(); await h.sleep(1500); }
  const before = await page.evaluate(() => document.querySelector("[data-selection-json]").dataset.selectionJson.slice(0, 60));
  await page.keyboard.down("Shift");
  await page.mouse.move(c.x + 30, c.y + 150); await page.mouse.down();
  await page.mouse.move(c.x + c.width - 20, c.y + c.height - 40, { steps: 10 });
  await h.sleep(500);
  const drawn = await page.evaluate(() => document.querySelectorAll("svg.selection-marquee").length);
  await page.mouse.up(); await page.keyboard.up("Shift"); await h.sleep(1500);
  const after = await page.evaluate(() => document.querySelector("[data-selection-json]").dataset.selectionJson.slice(0, 60));
  out.push({ label, before, drawn, after });
}
return out;
