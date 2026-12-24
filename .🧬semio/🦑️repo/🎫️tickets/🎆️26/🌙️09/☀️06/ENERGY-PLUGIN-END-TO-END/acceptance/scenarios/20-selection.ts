import {panel, rows, select, until, INSPECTOR, type Scenario} from "../lib.ts";

export const scenario: Scenario = {id: "selection", title: "Select in the tree and in 3D", async run(context) {
  const row = await select(context, "surface", /wall|wand/iu);
  context.check("tree selects a surface", row !== null, row ?? "no tree row opened a surface form");
  await context.shot("tree");
  await panel(context, "inspection");
  const host = context.page.locator('[data-surface-id*="energy.model.3d"]').first();
  const box = await host.boundingBox();
  if (!context.check("3d window has an extent", box && box.width > 100 && box.height > 100, JSON.stringify(box))) return;
  let picked: string | null = null;
  for (const [x, y] of [[0.5, 0.5], [0.5, 0.4], [0.4, 0.5], [0.6, 0.55], [0.5, 0.65]]) {
    await context.page.mouse.click(box.x + box.width * x!, box.y + box.height * y!);
    const found = await until(async () => {
      const json = await host.getAttribute("data-selection-json");
      return json && /"selectedIds":\s*\[\s*"/u.test(json) ? json : null;
    }, 3000, 100);
    if (found) {picked = found.value; context.measure("3d pick to selection", found.elapsed); break;}
  }
  context.check("3d pick selects", picked, picked?.slice(0, 200) ?? "no selection after five clicks");
  context.check("inspector follows", (await rows(context, `panel:${INSPECTOR}/`)).length > 0);
  await context.shot("3d");
}};
