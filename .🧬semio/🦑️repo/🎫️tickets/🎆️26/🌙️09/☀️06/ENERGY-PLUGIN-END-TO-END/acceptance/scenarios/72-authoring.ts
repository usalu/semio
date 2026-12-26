import {example, until, INSPECTOR, type Context, type Scenario, INSPECTION} from "../lib.ts";
import {activate, body, control, counts, deselect, families, listed, open, pick, redo, sweep, undo, type Family} from "../model.ts";

const FORM = /^energy-model-inspection\.(entity|surface|fenestration|zone|space|hvac|load|material|glazing|gas|construction|thermostat|shading)\.[^/]+\.(input|select|toggle|slider)$/u;
const READ_ONLY = ["adjacency_pairs"];

type Field = {key: string; kind: string; type: string};
const fields = async (context: Context): Promise<Field[]> => {
  const found = new Map<string, string>();
  await sweep(context, INSPECTOR, async () => {
    const seen: [string, string][] = await context.page.evaluate((prefix: string) => [...document.querySelectorAll(`[id^="${prefix}"]`)].map(element => [element.id.slice(element.id.lastIndexOf("/") + 1), element.getAttribute("type") ?? ""]), INSPECTION);
    for (const [key, type] of seen) if (FORM.test(key) && !/vertex|vertices|\.add\./u.test(key)) found.set(key.slice(INSPECTOR.length + 1), type);
    return false;
  });
  return [...found].map(([key, type]) => ({key, type, kind: key.slice(key.lastIndexOf(".") + 1)}));
};
const rank = (field: Field) => field.key.endsWith("name.input") ? 0 : field.type === "number" ? 1 : field.kind === "select" ? 2 : field.kind === "toggle" ? 3 : 4;
const state = async (context: Context, field: Field): Promise<string> => {
  const element = await control(context, field.key);
  if (!element) return "";
  if (field.kind === "input") return element.inputValue();
  if (field.kind === "toggle") return await element.getAttribute("aria-pressed") ?? await element.getAttribute("aria-checked") ?? "";
  return (await element.innerText()).trim();
};
const changed = (field: Field, before: string): string => {
  if (field.key.endsWith("name.input")) return "Acceptance entry";
  const number = Number(before);
  if (field.type !== "number" || !Number.isFinite(number)) return before + " edited";
  return String(Number.isInteger(number) && number >= 1 ? number + 1 : number > 0 ? number / 2 : 0.5);
};
const edit = async (context: Context, field: Field, before: string): Promise<boolean> => {
  const element = await control(context, field.key);
  if (!element) return false;
  if (field.kind === "toggle") return element.click().then(() => true, () => false);
  if (field.kind === "select") {
    await element.click();
    for (const option of await context.page.getByRole("option").all()) {
      if ((await option.innerText()).trim() !== before) return option.click().then(() => true, () => false);
    }
    await context.page.keyboard.press("Escape");
    return false;
  }
  await element.fill(changed(field, before));
  await element.press("Enter");
  return true;
};
/** 🔽️ Whether a select offers anything besides what it holds. */
const choosable = async (context: Context, field: Field): Promise<boolean> => {
  await (await control(context, field.key))?.click();
  const offered = await context.page.getByRole("option").count();
  await context.page.keyboard.press("Escape");
  return offered > 1;
};
const settles = (context: Context, field: Field, accept: (value: string) => boolean) => until(async () => accept(await state(context, field)), 15_000, 100);

const lifecycle = async (context: Context, family: Family): Promise<boolean> => {
  const id = family.family;
  const before = await listed(context, family);
  await deselect(context);
  await open(context, INSPECTOR, "add");
  if (!context.check(`${id} add row`, await activate(context, INSPECTOR, `${INSPECTOR}.add.${id}`))) return true;
  const began = performance.now();
  const grown = await counts(context, family, before.length + 1);
  if (!grown) return false;
  context.measure(`create ${id}`, performance.now() - began);
  context.check(`${id} create`, true);
  const created = grown.value!.find(row => !before.some(old => old.id === row.id))!;
  await undo(context);
  context.check(`${id} undo create`, await counts(context, family, before.length));
  await redo(context);
  context.check(`${id} redo create`, await counts(context, family, before.length + 1));
  if (!context.check(`${id} selects`, await pick(context, created.key), created.text)) return true;
  const candidates = (await fields(context)).sort((a, b) => rank(a) - rank(b));
  let field = candidates[0];
  while (field?.kind === "select" && candidates.length > 1 && !await choosable(context, field)) field = candidates[candidates.indexOf(field) + 1];
  if (context.check(`${id} has an editable field`, field || candidates.length || READ_ONLY.includes(id), candidates.map(entry => entry.key).join(", ")) && field) {
    const old = await state(context, field);
    const applied = await edit(context, field, old) && await settles(context, field, value => value !== old);
    if (context.check(`${id} edit`, applied, `${field.key}: ${old} -> ${await state(context, field)}`)) {
      await context.page.waitForTimeout(1500);
      await undo(context);
      context.check(`${id} undo edit`, await settles(context, field, value => value === old), `${field.key}: ${await state(context, field)}`);
    }
  }
  await pick(context, created.key);
  const remove = await control(context, "actions.delete");
  if (!context.check(`${id} delete row`, remove)) return true;
  await remove.click();
  context.check(`${id} delete`, await counts(context, family, before.length), (await body(context)).match(/[^\n]*(still|noch)[^\n]*/u)?.[0] ?? "");
  await undo(context);
  context.check(`${id} undo delete`, await counts(context, family, before.length + 1));
  return true;
};

export const scenario: Scenario = {id: "authoring", title: "Create, edit, delete and undo every collection of the catalogue", async run(context) {
  if (!context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  await context.page.waitForTimeout(5000);
  const only = process.env.ENERGY_FAMILIES?.split(","); let pending = families().filter(family => !only || only.includes(family.family));
  context.check("catalogue read", only || pending.length > 40, `${pending.length} families`);
  for (let pass = 0; pass < 3 && pending.length; pass++) {
    const blocked: Family[] = [];
    for (const family of pending) {
      try {
        if (!await lifecycle(context, family)) blocked.push(family);
      } catch (error) {
        context.check(`${family.family} ran`, false, String(error).split("\n")[0]);
        await context.page.keyboard.press("Escape");
      }
    }
    if (blocked.length === pending.length) pass = 2;
    pending = blocked;
  }
  for (const family of pending) context.check(`${family.family} create`, false, "no row appeared: " + ((await body(context)).match(/[^\n]*(first|Zuerst)[^\n]*/u)?.[0] ?? "no refusal shown"));
  await context.shot("authored");
}};
