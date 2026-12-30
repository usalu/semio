/** 🎄️ Changes an annual schedule's optional holiday day through the assembled editor and its history. */
import {INSPECTOR, example, until, type Context, type Scenario} from "../lib.ts";
import {activate, control, counts, deselect, families, listed, open, pick, redo, undo, type Row} from "../model.ts";

const NAME = "Acceptance holiday day";
const SLOT = "entity.holiday_daily_schedule_id.select";

/** 🌱️ Returns the newly authored row after the list publishes it. */
async function add(context: Context, id: "daily" | "weekly" | "annual"): Promise<Row | undefined> {
  const family = families().find(family => family.family === id)!;
  const previous = await listed(context, family);
  await deselect(context);
  await open(context, INSPECTOR, "add");
  if (!await activate(context, INSPECTOR, `${INSPECTOR}.add.${id}`)) return undefined;
  return (await counts(context, family, previous.length + 1))?.value?.find(row => !previous.some(old => old.id === row.id));
}

export const scenario: Scenario = {id: "holiday-schedule", title: "Annual holiday schedule selection and undo", async run(context) {
  if (!context.check("BESTEST 600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  const daily = await add(context, "daily");
  if (!context.check("daily schedule added", daily) || !daily) return;
  if (!context.check("daily schedule selected", await pick(context, daily.key))) return;
  const name = await control(context, "entity.name.input");
  if (!context.check("daily schedule name editable", name)) return;
  await name.fill(NAME);
  await name.press("Enter");
  const family = families().find(family => family.family === "daily")!;
  if (!context.check("daily schedule rename published", await until(async () => (await listed(context, family)).some(row => row.id === daily.id && row.text.includes(NAME)), 20_000, 200))) return;
  if (!context.check("weekly schedule added", await add(context, "weekly"))) return;
  const annual = await add(context, "annual");
  if (!context.check("annual schedule added", annual) || !annual) return;
  if (!context.check("annual schedule selected", await pick(context, annual.key))) return;
  const cleared = await context.page.locator("html").getAttribute("lang") === "de" ? "Keine" : "None";
  const shown = (text: string) => until(async () => (await (await control(context, SLOT))?.innerText({timeout: 2000}))?.trim() === text, 15_000, 200);
  const choose = async (text: string) => {
    const select = await control(context, SLOT);
    if (!select || !await select.click({timeout: 5000}).then(() => true, () => false)) return false;
    return context.page.getByRole("option", {name: text, exact: true}).click({timeout: 5000}).then(() => true, () => false);
  };
  if (!context.check("new annual schedule has no holiday day", await shown(cleared))) return;
  if (!context.check("selecting the authored day applies it", await choose(NAME) && await shown(NAME))) return;
  await undo(context);
  if (!context.check("undo restores the empty holiday day", await shown(cleared))) return;
  await redo(context);
  if (!context.check("redo restores the authored holiday day", await shown(NAME))) return;
  if (!context.check("choosing None clears the holiday day", await choose(cleared) && await shown(cleared))) return;
  await undo(context);
  context.check("undoing the clear restores the same authored day", await shown(NAME));
}};
