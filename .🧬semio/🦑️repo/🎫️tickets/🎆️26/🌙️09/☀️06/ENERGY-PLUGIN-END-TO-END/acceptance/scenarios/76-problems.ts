import {example, shows, until, INSPECTOR, type Context, type Scenario} from "../lib.ts";
import {activate, body, control, deselect, entries, families, language, listed, pick, undo} from "../model.ts";

const NO_LAYERS = /construction has no layers|Konstruktion hat keine Schichten/u;
const IN_USE = /is still used by|wird noch verwendet von/u;

const family = (key: string) => families().find(entry => entry.family === key)!;
const problems = async (context: Context) => {
  await deselect(context);
  return (await entries(context, INSPECTOR)).filter(row => /\.problems\.(\d+|none)$/u.test(row.key));
};
const remove = async (context: Context): Promise<boolean> => {
  const button = await control(context, "actions.delete");
  return Boolean(button) && button.click().then(() => true, () => false);
};

export const scenario: Scenario = {id: "problems", title: "Live problems and delete refusals", async run(context) {
  if (!context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  const clean = await problems(context);
  context.check("problems section", clean.length, clean.map(row => row.text).join(" | ").slice(0, 300));
  const constructions = await listed(context, family("constructions"));
  if (!context.check("a construction", constructions.length)) return;
  const target = constructions[0]!;
  const name = target.text.split(" · ")[0]!.replace(/^○ /u, "");

  context.check("construction selected", await pick(context, target.key), target.text);
  context.check("delete of a used construction is offered", await remove(context));
  context.check("delete refused with the users named", await shows(context, IN_USE, 10_000));
  context.check("construction survives", (await listed(context, family("constructions"))).length === constructions.length);
  await context.shot("refused-construction");

  const materials = await listed(context, family("materials"));
  await pick(context, materials[0]!.key);
  await remove(context);
  context.check("delete of a used material is refused", await shows(context, IN_USE, 10_000) && (await listed(context, family("materials"))).length === materials.length);

  const zones = await listed(context, family("zones"));
  await pick(context, zones[0]!.key);
  await remove(context);
  context.check("delete of a used zone is refused", await shows(context, IN_USE, 10_000) && (await listed(context, family("zones"))).length === zones.length);

  await pick(context, target.key);
  let removed = 0;
  for (; removed < 8; removed++) {
    const button = await control(context, "construction.layer.0.remove.button");
    if (!button) break;
    const began = performance.now();
    await button.click();
    await context.page.waitForTimeout(1500);
    if (!removed) context.measure("edit to problem", performance.now() - began);
  }
  context.check("layers removed", removed > 0, `${removed} layers of ${name}`);
  const found = await until(async () => (await problems(context)).find(row => NO_LAYERS.test(row.text)), 20_000, 200);
  if (context.check("empty construction is reported live", found, found?.value?.text ?? "")) {
    context.check("problem names the construction", found!.value!.text.includes(name), found!.value!.text);
    context.check("problem row activates", await activate(context, INSPECTOR, found!.value!.key));
    context.check("problem selects its entity", await until(async () => await (await control(context, "construction.name.input"))?.inputValue() === name, 10_000, 200));
    context.check("tree marks the selection", (await listed(context, family("constructions"))).find(row => row.key === target.key)?.selected);
    await context.shot("problem");
  }
  for (let step = 0; step < removed; step++) {
    await undo(context);
    await context.page.waitForTimeout(500);
  }
  context.check("undo clears the problem", await until(async () => !(await problems(context)).some(row => NO_LAYERS.test(row.text)), 20_000, 200));

  if (context.check("switch to German", await language(context, /deutsch|german/iu))) {
    await pick(context, target.key);
    await remove(context);
    context.check("refusal in German", await shows(context, /wird noch verwendet von[\s\S]*Diese zuerst löschen oder umhängen/u, 10_000));
    await pick(context, zones[0]!.key);
    await remove(context);
    context.check("zone refusal in German", await shows(context, /wird noch verwendet von/u, 10_000));
    context.check("refusal speaks the chosen language only", !/is still used by/u.test(await body(context)));
    context.check("problems titled in German", (await problems(context)).every(row => !/No problems/u.test(row.text)));
    context.check("switch to English", await language(context, /english|englisch/iu));
  }
}};
