/** 🩺️ Wave A row 6: run findings are a table whose rows select the entity they name. */
import {example, shows, start, until, COMPLETE, type Context, type Scenario} from "../lib.ts";
import {german, load, press, scene, EXAMPLE} from "./90-weather.ts";

const TAB = /^(results|ergebnisse)$/iu;
const SECTION = '[id$="energy.results.section.select"]';
const OPTION = {en: /findings|warnings|diagnostics/iu, de: /befunde|warnungen|diagnose|hinweise/iu};
const ROWS = '[id*="energy.results."]:is(tr, [role="row"], [role="treeitem"])[id*="finding"], [id*="energy.results."]:is(tr, [role="row"], [role="treeitem"])[id*="warning"], [id*="energy.results."]:is(tr, [role="row"], [role="treeitem"])[id*="diagnostic"]';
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
  await start(context);
  return context.check("annual run completes", await shows(context, COMPLETE, 600_000));
}

const selection = async (context: Context) => /"selectedIds":\s*\[\s*"/u.test(await scene(context, "data-selection-json"));

export const scenario: Scenario = {id: "findings", title: "Findings table selects entities", async run(context) {
  if (!await load(context)) return;
  let listed = 0;
  for (const [name, pattern] of RUNS) {
    if (name !== "600" && !context.check(`${name} loaded`, await example(context, pattern) !== null)) continue;
    if (!await simulate(context)) continue;
    if (!context.pending("findings section offered", await section(context, OPTION.en), "results section selector")) return;
    listed = (await until(() => context.page.locator(ROWS).count(), 10_000, 200))?.value as number | undefined ?? 0;
    if (listed) break;
  }
  if (!context.pending("findings listed as rows", listed, `${listed} rows`)) return;
  await context.shot("findings");
  let selected = false;
  for (let at = 0; at < Math.min(listed, 6) && !selected; at++) {
    const row = context.page.locator(ROWS).nth(at);
    await row.focus().catch(() => {});
    await context.page.keyboard.press("Enter");
    selected = Boolean(await until(() => selection(context), 3000, 200));
  }
  context.pending("Enter on a row selects the entity", selected);
  context.pending("findings in German", await german(context, () => section(context, OPTION.de)));
}};
