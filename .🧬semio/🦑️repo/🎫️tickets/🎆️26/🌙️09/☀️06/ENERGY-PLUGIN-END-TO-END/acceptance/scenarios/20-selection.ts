import {panel, rows, select, until, INSPECTION, MODEL, type Scenario} from "../lib.ts";
import {activate, ARTIFACT, control, deselect, families, listed} from "../model.ts";

export const scenario: Scenario = {id: "selection", title: "Select in the tree and in 3D", async run(context) {
  const row = await select(context, "surface", /·\s*(exteriorWall|interiorWall)$/u);
  context.check("tree selects a surface", row !== null, row ?? "no tree row opened a surface form");
  await context.shot("tree");
  await panel(context, "inspection");
  const zone = (await listed(context, families().find(family => family.family === "zones")!))[0];
  if (context.check("zone target is present", zone) && zone) {
    await context.page.getByRole("tab", {name: /^Results$/u}).first().click();
    await deselect(context);
    const clicked = await activate(context, ARTIFACT, zone.key);
    const selector = `[id$="␟${zone.key}"][aria-selected="true"], [id$="/${zone.key}"][aria-selected="true"]`;
    const followed = clicked && await until(async () => await context.page.locator(selector).count() > 0 && Boolean(await control(context, "zone.name.input")), 10_000, 150);
    context.check("one tree click updates the inspector with Results in front", followed);
    await context.page.getByRole("tab", {name: /^Model$/u}).first().click();
  }
  await deselect(context);
  const host = context.page.locator(MODEL).first();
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
  context.check("inspector follows", (await rows(context, INSPECTION)).length > 0);
  await context.shot("3d");
}};
