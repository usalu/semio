import {example, until, MOD, type Context, type Scenario} from "../lib.ts";
import {control, deselect, families, listed, pick, undo} from "../model.ts";

/** ✍️ Edits, undoes and restarts while a simulation of the model is still running: the run belongs to the model it started from and the document stays editable. */
export const scenario: Scenario = {id: "editrun", title: "Editing during a simulation", async run(context) {
  await example(context, /bestest[ -]?900\b/iu);
  await context.page.waitForTimeout(4000);
  await deselect(context);
  const zones = families().find(entry => entry.family === "zones")!;
  const zone = (await until(async () => (await listed(context, zones))[0], 30_000, 300))!.value!;
  await pick(context, zone.key);
  for (let round = 0; round < 6; round++) {
    const before = context.errors.length;
    await context.page.keyboard.press("Escape");
    await context.page.keyboard.press(MOD + "+Enter");
    await context.page.waitForTimeout(400 + round * 900);
    const field = await control(context, "zone.name.input");
    await field?.fill(`During run ${round}`);
    await field?.press("Enter");
    await context.page.waitForTimeout(3000);
    if (round % 2) await undo(context);
    await context.page.waitForTimeout(3000);
    const value = await (await control(context, "zone.name.input"))?.inputValue().catch(() => "gone");
    if (!context.check(`round ${round}`, context.errors.length === before && value !== "gone", `${value} ${context.errors.slice(before).join(" ; ").slice(0, 300)}`)) return;
  }
}};
