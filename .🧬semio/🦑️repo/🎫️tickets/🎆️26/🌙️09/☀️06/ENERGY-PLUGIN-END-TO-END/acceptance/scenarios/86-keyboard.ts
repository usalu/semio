import {boot, shows, COMPLETE, MOD, type Scenario, ARTIFACT} from "../lib.ts";
import {focused, reach} from "../files.ts";

export const scenario: Scenario = {id: "keyboard", title: "Load, select, edit, draw, run and read results with the keyboard only", async run(context) {
  await boot(context);
  const {keyboard} = context.page;
  const step = async (id: string, done: unknown) => context.check(id, done, done ? "" : JSON.stringify(await focused(context)));
  const press = async (...keys: string[]) => {
    for (const key of keys) await keyboard.press(key);
    await context.page.waitForTimeout(400);
  };
  const activate = async (id: string, matches: Parameters<typeof reach>[1], key = "Tab") => {
    const reached = await reach(context, matches, key);
    if (reached) await press("Enter");
    return step(id, reached);
  };
  const search = async (name: string) => {
    await press(MOD + "+p");
    await keyboard.type(name);
    await press("Enter");
  };

  if (!await activate("example picker reached", at => at.id === "playground.navbar.fixture")) return;
  await activate("example chosen", at => /BESTEST 600$/u.test(at.label), "ArrowDown");
  await context.page.waitForTimeout(3000);
  await activate("tree panel opened", at => at.id === "framework.panel.artifact");
  await step("tree entered", await reach(context, at => at.id.startsWith(ARTIFACT) && at.role === "treeitem"));
  await step("zone selected", await reach(context, at => /^Zone\b/u.test(at.text) && !/Zones/u.test(at.text), "ArrowDown", 40));
  await press("Enter");
  await activate("inspector opened", at => at.id === "framework.panel.inspection");
  if (await step("name field reached", await reach(context, at => at.id.endsWith("zone.name.input")))) {
    await press(MOD + "+a");
    await keyboard.type("Keyboard room");
    await press("Enter");
    await step("edit applies", await shows(context, /Keyboard room/u, 30_000));
    await press(MOD + "+z");
    await step("undo by chord", await context.page.waitForFunction(() => !document.body.innerText.includes("Keyboard room"), undefined, {timeout: 15_000}).then(() => true, () => false));
    await press(MOD + "+Shift+z");
  }
  await press("Escape");

  await search("Draw zone by values");
  for (const [label, value] of [[/Zone name/u, "Typed zone"], [/Footprint points/u, "20,0 24,0 24,3 20,3"]] as const) {
    if (!await step(`field ${label.source} reached`, await reach(context, at => at.tag === "INPUT" && label.test(at.label)))) continue;
    await keyboard.type(value);
  }
  await activate("command executed", at => /^Execute$/u.test(at.label));
  await step("typed zone drawn", await shows(context, /Typed zone/u, 30_000));
  await context.shot("drawn");

  await press(MOD + "+Enter");
  if (!await shows(context, /energy simulation|quality tiers|Run:|final result/iu, 10_000)) {
    await activate("tool category reached", at => at.id === "framework.category.tool");
    await press(MOD + "+Enter");
  }
  await step("annual run by chord", await shows(context, COMPLETE, 600_000));
  await search("Results");
  if (!await step("results window opened by the search", await shows(context, /Annual summary/u, 10_000))) return;
  if (await step("section select reached", await reach(context, at => at.id.endsWith("energy.results.section.select")))) {
    await press("Enter");
    await activate("summary chosen", at => at.label === "Annual summary", "ArrowDown");
  }
  await step("result rows reached", await reach(context, at => at.id.startsWith("energy.results.table.") || at.id.includes("/energy.results.table.")));
  const first = (await focused(context))?.text;
  await press("ArrowDown");
  await step("arrow reads the next row", (await focused(context))?.text !== first);
  await step("figures visible", await shows(context, /Site energy consumption/u));
  await context.shot("read");
}};
