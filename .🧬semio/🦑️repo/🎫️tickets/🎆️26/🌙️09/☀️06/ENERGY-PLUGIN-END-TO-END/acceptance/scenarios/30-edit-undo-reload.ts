import {boot, fill, panel, rows, select, until, value, MOD, type Scenario} from "../lib.ts";

const NAME = "zone.name.input", renamed = "Acceptance zone";
const listed = async (context: Parameters<Scenario["run"]>[0], name: string) => (await rows(context, "panel:energy-model-artifact/")).some(row => row.text.includes(name));

export const scenario: Scenario = {id: "edit", title: "Edit a value, undo, redo, reload", async run(context) {
  const row = await select(context, "zone", /zone|back|sun/iu);
  if (!context.check("zone selected", row !== null, row ?? "no tree row opened a zone form")) return;
  const original = await value(context, NAME);
  if (!context.check("name field", original !== null, String(original))) return;
  await fill(context, NAME, renamed);
  const shown = await until(async () => (await context.page.locator("body").innerText()).includes(renamed) && await value(context, NAME) === renamed, 30_000, 20);
  if (context.check("edit applies", shown !== null)) context.measure("edit to visible", shown!.elapsed);
  await panel(context, "artifact");
  context.check("tree shows the new name", await until(() => listed(context, renamed), 10_000));
  await context.shot("renamed");
  await context.page.keyboard.press(MOD + "+z");
  const undone = await until(async () => !await listed(context, renamed), 15_000, 20);
  if (context.check("undo", undone !== null)) context.measure("undo to visible", undone!.elapsed);
  await context.page.keyboard.press(MOD + "+Shift+z");
  const redone = await until(() => listed(context, renamed), 15_000, 20);
  if (context.check("redo", redone !== null)) context.measure("redo to visible", redone!.elapsed);
  await context.page.waitForTimeout(3000);
  await boot(context);
  await panel(context, "artifact");
  context.check("reload keeps the document", await until(() => listed(context, renamed), 30_000, 200));
  await context.shot("reloaded");
}};
