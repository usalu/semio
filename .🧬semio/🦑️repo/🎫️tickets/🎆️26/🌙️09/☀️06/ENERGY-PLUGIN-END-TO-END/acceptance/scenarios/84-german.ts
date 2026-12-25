import {join} from "node:path";
import {writeFileSync} from "node:fs";
import {click, example, panel, select, shows, type Context, type Scenario} from "../lib.ts";
import {annual, command, control, fresh, language, options, results, section} from "../files.ts";

const DATA = /BESTEST|Demo|^(North|South|East|West)\b|^(Roof|Floor|Zone)\b.{0,3}$|EnergyPlus|GModG|BGBl|JSON|IDF|ZIP|CSV|HTML|XLSX|DSL|PMV|HVAC/u;
const ENGLISH = /\b(Add|Apply|Area|Assign|Balance|Building|Cancel|Ceiling|Clear|Comfort|Conductivity|Conduction|Construction|Cooling|Create|Currency|Day|Delete|Depth|Discard|Draw|Edit|Electricity|Emission|Energy|Execute|Export|Figure|File|Gain|Heating|Height|Hours?|Import|Load|Loads|Match|Month|Move|Name|New|None|Open|Peaks?|Period|Prices|Primary|Quantity|Remove|Reset|Results|Run|Save|Schedules?|Search|Section|Select|Settings|Shading|Simulation|Site|Solar|Sources?|Space|Structure|Summary|Surfaces?|Thickness|Time|Total|Weather|Week|Width|Windows?|Zones)\b/u;
const RAW = /\{\w+\}|\b[a-z]+(?:[A-Z][a-z0-9]*)+\b|\b(?:ui|os|framework|energy|command|action|panel)\.[a-z][\w-]*(?:\.[\w-]+)+/u;
const SECTIONS = ["Jahresübersicht", "Monatsverbrauch", "Strombilanz", "Monatsbilanz Strom", "Stundenwerte", "Jahresdauerlinie", "Zonen-Wärmebilanz", "Spitzen", "Behaglichkeitsstunden", "Laufvergleich", "Ignoriert und angenähert", "Energiepreise", "Primärenergie- und Emissionsfaktoren", "Primärenergie und Emissionen"];

/** 🔤️ Every visible chrome text of the page: controls, headings, cells, names and hints. */
const chrome = (context: Context): Promise<string[]> => context.page.evaluate(() => {
  const found = new Set<string>();
  for (const element of document.querySelectorAll<HTMLElement>('label, button, h1, h2, h3, h4, th, dt, legend, caption, p, [role="columnheader"], [role="gridcell"], [role="menuitem"], [role="option"], [role="tab"], [role="treeitem"], [aria-label], [title], [placeholder]')) {
    if (!element.getClientRects().length || element.closest("canvas, script, style, .sr-only")) continue;
    for (const text of [element.children.length ? "" : element.textContent, element.getAttribute("aria-label"), element.getAttribute("title"), element.getAttribute("placeholder")]) {
      const trimmed = (text ?? "").trim().replace(/\s+/gu, " ");
      if (trimmed) found.add(trimmed);
    }
  }
  return [...found];
});

export const scenario: Scenario = {id: "german", title: "All energy texts in German", async run(context) {
  await fresh(context);
  await example(context, /bestest[ -]?600\b/iu);
  if (!context.check("switch to German", await language(context, "de"))) return;
  await context.page.keyboard.press("Escape");
  const offenders = new Map<string, string>();
  let seen = 0;
  const audit = async (where: string) => {
    const texts = await chrome(context);
    seen += texts.length;
    for (const text of texts) if (!DATA.test(text) && (ENGLISH.test(text) || RAW.test(text) || / \/ .*\b(the|of|is)\b/u.test(text)) && !offenders.has(text)) offenders.set(text, where);
    await context.shot(where);
  };
  await panel(context, "artifact");
  await audit("tree");
  for (const [kind, pattern] of [["zone", /zone/iu], ["surface", /wall|wand/iu], ["fenestration", /window|fenster/iu]] as const) {
    if (context.check(`inspector of a ${kind}`, await select(context, kind, pattern))) await audit("inspector-" + kind);
  }
  context.check("window tabs", await shows(context, /Modell[\s\S]*Ergebnisse|Ergebnisse[\s\S]*Modell/u) && await shows(context, /Struktur/u) && await shows(context, /Energiesimulation/u));
  for (const id of await context.page.evaluate(() => [...document.querySelectorAll('[id^="ui.menuBar."]')].map(element => element.id))) {
    await click(context, id);
    await context.page.waitForTimeout(300);
    await audit("menu-" + id.split(".").pop());
    await context.page.keyboard.press("Escape");
  }
  await command(context, "draw-zone");
  await context.page.waitForTimeout(500);
  await audit("commands");
  context.check("typed drawing command in German", await shows(context, /Zone nach Werten zeichnen/u));
  await context.page.keyboard.press("Escape");
  context.check("annual run", await annual(context));
  await audit("simulation");
  if (context.check("results tab", await results(context))) {
    for (const [index, name] of SECTIONS.entries()) {
      if (!context.check(`section ${name}`, await section(context, new RegExp(`^${name}$`, "u")))) continue;
      await audit("results-" + index);
      if (name === "Stundenwerte") for (const select of ["trace", "span", "zone"]) context.check(`${select} options in German`, !(await options(context, control(select + ".select"))).some(option => !DATA.test(option) && ENGLISH.test(option)));
      if (name === "Jahresübersicht") context.check("decimal comma", await shows(context, /\d,\d/u));
    }
  }
  writeFileSync(join(context.out, "german-untranslated.json"), JSON.stringify([...offenders].map(([text, where]) => ({where, text})), null, 2));
  context.check("texts inspected", seen > 200, `${seen} texts`);
  context.check("no English or raw keys", !offenders.size, `${offenders.size}: ${[...offenders].slice(0, 12).map(([text, where]) => `${where}: ${text}`).join(" ; ")}`);
  await language(context, "en");
}};
