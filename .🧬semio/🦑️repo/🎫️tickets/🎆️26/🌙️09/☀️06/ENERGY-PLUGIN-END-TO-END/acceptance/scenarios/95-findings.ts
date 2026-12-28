/** 🩺️ Wave A row 6: run findings are a table whose rows select the entity they name. */
import {annual} from "../files.ts";
import {fill, select, until, value, type Context, type Scenario} from "../lib.ts";
import {german, load, press, scene} from "./90-weather.ts";

const TAB = /^(results|ergebnisse)$/iu;
const SECTION = '[id$="energy.results.section.select"]';
const OPTION = {en: /findings|warnings|diagnostics/iu, de: /befunde|warnungen|diagnose|hinweise/iu};
const ROWS = '[id*="energy.results.findings.list."][role="treeitem"]';
const SURFACES = [{name: "South Wall", id: "40"}, {name: "East Wall", id: "41"}] as const;

/** 🗃️ Shows one section of the results window, chosen by its localized label. */
export async function section(context: Context, label: RegExp): Promise<boolean> {
  await context.page.getByRole("tab", {name: TAB}).first().click({timeout: 8000}).catch(() => {});
  if (!await press(context, SECTION)) return false;
  const option = context.page.getByRole("option", {name: label}).first();
  if (!await option.click({timeout: 5000}).then(() => true, () => false)) {await context.page.keyboard.press("Escape"); return false;}
  return true;
}

/** 🏁️ Completes one annual run of the loaded example. */
export async function simulate(context: Context): Promise<boolean> {
  return context.check("a new annual run finalizes", await annual(context));
}

async function selection(context: Context): Promise<string> {
  const raw = await scene(context, "data-selection-json");
  if (!raw) return "";
  const {selectedIds} = JSON.parse(raw);
  return Array.isArray(selectedIds) && selectedIds.length ? JSON.stringify([...selectedIds].sort()) : "";
}

export const scenario: Scenario = {id: "findings", title: "Findings table selects entities", async run(context) {
  if (!await load(context)) return;
  for (const surface of SURFACES) {
    if (!context.check(`${surface.name} selected`, await select(context, "surface", new RegExp(surface.name, "u")))) return;
    if (!context.check(`${surface.name} multiplier changed`, await fill(context, "surface.multiplier.input", "2") && await until(async () => Number(await value(context, "surface.multiplier.input")) === 2, 10_000, 200))) return;
  }
  if (!await simulate(context)) return;
  if (!context.pending("findings section offered", await section(context, OPTION.en), "results section selector")) return;
  for (const surface of SURFACES) {
    const row = context.page.locator(ROWS).filter({hasText: `↳ ${surface.name}`}).first();
    if (!context.pending(`${surface.name} finding listed`, await until(() => row.count(), 10_000, 200))) return;
    await row.press("Enter");
    const expected = JSON.stringify([surface.id]);
    context.pending(`Enter selects ${surface.name} alone`, await until(async () => await selection(context) === expected, 10_000, 200), `expected ${expected}; selected ${await selection(context)}`);
  }
  await context.shot("findings");
  context.pending("findings in German", await german(context, () => section(context, OPTION.de)));
}};
