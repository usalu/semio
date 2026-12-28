/** 🆕️ A new blank model and the model it replaces remain independently reopenable after edits. */
import {boot, example, fill, select, shows, until, type Context, type Scenario} from "../lib.ts";
import {menu} from "../files.ts";
import {command, families, listed} from "../model.ts";
import {fresh, language, ZONE} from "./90-weather.ts";
import fixture from "../../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";

const labels = {
  en: {new: /^New\b/u, save: /^Save\b/u, recent: /^Recent Documents/u, blank: /No zones yet\. Draw one/u},
  de: {new: /^Neu\b/u, save: /^Speichern\b/u, recent: /^Zuletzt verwendet/u, blank: /Noch keine Zonen\. Zone zeichnen/u},
} as const;
const PRIOR = "Prior model acceptance zone", NEW = "New model acceptance zone";
const family = families().find(entry => entry.family === "zones")!;
const dialog = (context: Context) => context.page.locator('[data-semio-documents][role="dialog"]');
const currentId = async (context: Context) => dialog(context).locator('[data-document-open][aria-current="true"]').first().getAttribute("data-document-open").catch(() => null);
const has = async (context: Context, name: string) => (await listed(context, family)).some(row => row.text.includes(name));
const recent = async (context: Context, locale: keyof typeof labels) =>
  await menu(context, "file", labels[locale].recent) && await dialog(context).waitFor({state: "visible", timeout: 15_000}).then(() => true, () => false);
const openId = async (context: Context, id: string): Promise<boolean> => {
  const buttons = dialog(context).locator("[data-document-open]");
  for (let index = 0; index < await buttons.count(); index++) {
    const button = buttons.nth(index);
    if (await button.getAttribute("data-document-open") === id) return button.click({timeout: 8000}).then(() => true, () => false);
  }
  return false;
};

/** 📄️ Exercises both language variants in independent browser profiles. */
async function exercise(context: Context, locale: keyof typeof labels): Promise<void> {
  const check = (name: string, value: unknown, detail = "") => context.check(`${locale}: ${name}`, value, detail);
  if (!check("language selected", await language(context, locale))) return;
  if (!check("example loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  if (!check("prior zone selected", await select(context, "zone", ZONE))) return;
  if (!check("prior zone renamed", await fill(context, "zone.name.input", PRIOR) && await until(() => has(context, PRIOR), 30_000, 200))) return;
  if (!check("prior model saved", await menu(context, "file", labels[locale].save))) return;
  if (!check("recent documents opens", await recent(context, locale))) return;
  const before = await until(() => currentId(context), 30_000, 200);
  if (!check("prior model has a kept identity", before?.value)) return;
  const oldId = before?.value;
  if (!oldId) return;
  await context.page.keyboard.press("Escape");
  if (!check("New is offered", await menu(context, "file", labels[locale].new))) return;
  if (!check("new model is blank", await shows(context, labels[locale].blank, 30_000) && !await has(context, PRIOR))) return;
  if (!check("new zone command accepted", await command(context, "draw-zone", {...fixture.offlineReload.zone, name: NEW}))) return;
  if (!check("new model edit appears", await until(() => has(context, NEW), 30_000, 200))) return;
  if (!check("recent documents lists new model", await recent(context, locale))) return;
  const current = await until(() => currentId(context), 30_000, 200);
  if (!check("new model has a different kept identity", current?.value && current.value !== oldId)) return;
  const newId = current?.value;
  if (!newId) return;
  await context.page.keyboard.press("Escape");
  if (!check("editor reloads", await boot(context) !== null)) return;
  if (!check("language selected after reload", await language(context, locale))) return;
  if (!check("recent documents opens after reload", await recent(context, locale))) return;
  if (!check("prior kept document opens", await openId(context, oldId))) return;
  if (!check("prior edit survives", await until(() => has(context, PRIOR), 60_000, 300) && !await has(context, NEW))) return;
  if (!check("recent documents opens again", await recent(context, locale))) return;
  if (!check("new kept document opens", await openId(context, newId))) return;
  check("new edit survives", await until(() => has(context, NEW), 60_000, 300) && !await has(context, PRIOR));
}

export const scenario: Scenario = {id: "new-file", title: "New model keeps both edited documents", async run(context) {
  for (const locale of ["en", "de"] as const) await fresh(context, inner => exercise(inner, locale));
}};
