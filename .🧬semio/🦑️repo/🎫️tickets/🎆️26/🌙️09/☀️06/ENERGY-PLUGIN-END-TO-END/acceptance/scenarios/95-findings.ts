/** 🩺️ Wave A row 6: run findings are a table whose rows select the entity they name. */
import {annual} from "../files.ts";
import {example, until, type Context, type Scenario} from "../lib.ts";
import {german, load, press, scene, EXAMPLE} from "./90-weather.ts";

const TAB = /^(results|ergebnisse)$/iu;
const SECTION = '[id$="energy.results.section.select"]';
const OPTION = {en: /findings|warnings|diagnostics/iu, de: /befunde|warnungen|diagnose|hinweise/iu};
const ROWS = '[id*="energy.results.findings.list."][role="treeitem"]';
const RUNS = [["600", EXAMPLE], ["demo", /^demo$/iu]] as const;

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
  let listed = 0;
  for (const [name, pattern] of RUNS) {
    if (name !== "600" && !context.check(`${name} loaded`, await example(context, pattern) !== null)) continue;
    if (!await simulate(context)) continue;
    if (!context.pending("findings section offered", await section(context, OPTION.en), "results section selector")) return;
    listed = (await until<number>(() => context.page.locator(ROWS).count(), 10_000, 200))?.value ?? 0;
    if (listed) break;
  }
  if (!context.pending("findings listed as rows", listed, `${listed} rows`)) return;
  await context.shot("findings");
  let selected = false;
  for (let at = 0; at < Math.min(listed, 6) && !selected; at++) {
    const row = context.page.locator(ROWS).nth(at);
    const before = await selection(context);
    await row.press("Enter");
    selected = Boolean(await until(async () => {
      const after = await selection(context);
      return after !== "" && after !== before;
    }, 3000, 200));
  }
  context.pending("Enter on a finding row changes the selected entities", selected);
  context.pending("findings in German", await german(context, () => section(context, OPTION.de)));
}};
