/** 🧮️ Wave A row 3: one inspector edit applies to every selected entity as one undo step. */
import {click, fill, panel, value, MOD, until, type Context, type Scenario} from "../lib.ts";
import {german, inspector, load, undo} from "./90-weather.ts";

const WALL = /wall|wand/iu;
const FIELD = "surface.multiplier.input";
const COUNT = {en: /\b2 selected\b/iu, de: /\b2 ausgewählt\b/iu};

const values = async (context: Context, ids: string[]): Promise<string> => {
  const found: (string | null)[] = [];
  for (const id of ids) {
    await panel(context, "artifact");
    await click(context, id);
    await panel(context, "inspection");
    await context.page.waitForTimeout(500);
    found.push(await value(context, FIELD));
  }
  return found.join(",");
};
const both = async (context: Context, ids: string[]) => {
  await panel(context, "artifact");
  await click(context, ids[0]!);
  await context.page.locator(`[id="${ids[1]}"]`).first().focus();
  await context.page.keyboard.press(MOD + "+Enter");
  if (!/selected/iu.test((await panel(context, "inspection")).map(row => row.text).join(" "))) {
    await panel(context, "artifact");
    await context.page.locator(`[id="${ids[1]}"]`).first().click({modifiers: [MOD]});
  }
  await panel(context, "inspection");
  return until(async () => COUNT.en.test(await inspector(context)), 5000, 200);
};

export const scenario: Scenario = {id: "multi-edit", title: "Edit several selected entities at once", async run(context) {
  if (!await load(context)) return;
  const ids = (await panel(context, "artifact")).filter(row => WALL.test(row.text)).slice(0, 2).map(row => row.id);
  if (!context.check("two walls listed", ids.length === 2, ids.join(", "))) return;
  const before = await values(context, ids);
  if (!context.check("two walls selected", await both(context, ids), "Mod+Enter or Mod+click adds to the selection")) return;
  context.check("selection counted in German", await german(context, async () => {await panel(context, "inspection"); return until(async () => COUNT.de.test(await inspector(context)), 5000, 200);}));
  await both(context, ids);
  context.pending("keyboard commits the field", await fill(context, FIELD, "3"));
  await context.page.waitForTimeout(2000);
  const after = await values(context, ids);
  context.pending("edit applies to all selected", after === "3,3", `${before} → ${after}`);
  await context.shot("edited");
  await undo(context);
  await context.page.waitForTimeout(2000);
  const restored = await values(context, ids);
  context.pending("one undo restores all", after === "3,3" && restored === before, `${restored}, expected ${before}`);
}};
