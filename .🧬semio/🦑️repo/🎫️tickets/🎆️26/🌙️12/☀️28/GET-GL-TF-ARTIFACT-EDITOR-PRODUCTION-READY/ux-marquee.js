await page.locator('[id="playground.navbar.fixture"]').click();
await page.getByRole("option", { name: "Material balls", exact: true }).click();
await h.sleep(8000);
const c = await h.canvas().boundingBox();
const drag = async (name, keys) => {
  for (const k of keys) await page.keyboard.down(k);
  await page.mouse.move(c.x + 30, c.y + 150); await page.mouse.down();
  await page.mouse.move(c.x + c.width / 2, c.y + c.height / 2, { steps: 8 });
  await page.mouse.move(c.x + c.width - 40, c.y + c.height - 160, { steps: 8 });
  await h.sleep(600); await h.shot(name + "-during");
  await page.mouse.up(); for (const k of keys) await page.keyboard.up(k);
  await h.sleep(2000); await h.shot(name + "-after");
};
await drag("shiftdrag", ["Shift"]);
return { c };
