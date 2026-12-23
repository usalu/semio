/** 🗄️ What the page keeps in its storages, and what the menus and panels offer, after a reload. */
export default async (j: any) => {
  const kept = await j.page.evaluate(() => JSON.stringify(Object.fromEntries(Object.entries(localStorage).map(([key, value]) => [key, String(value).slice(0, 700)])), null, 1));
  const items: string[] = [];
  await j.page.locator('[id="ui.menuBar.compact"]').first().tap({ timeout: 8_000 });
  await j.page.waitForTimeout(700);
  items.push(`menu ${JSON.stringify(await j.page.getByRole("menuitem").allTextContents())}`);
  await j.page.getByRole("menuitem", { name: /File|Datei/u }).first().tap({ timeout: 8_000 }).catch(() => undefined);
  await j.page.waitForTimeout(700);
  items.push(`file ${JSON.stringify(await j.page.getByRole("menuitem").allTextContents())}`);
  await j.shot("menu");
  await j.page.keyboard.press("Escape"); await j.page.keyboard.press("Escape");
  return `${kept}\n${items.join("\n")}`;
};
