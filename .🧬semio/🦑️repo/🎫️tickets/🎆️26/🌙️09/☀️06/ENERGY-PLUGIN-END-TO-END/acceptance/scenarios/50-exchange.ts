import {existsSync, statSync} from "node:fs";
import {join} from "node:path";
import {menu, openFile} from "../files.ts";
import {choose, entries, execute, panel, ready, type Scenario} from "../lib.ts";

const EXPORT = /Export model|Modell exportieren/u, OPEN = /Open File|Datei öffnen/u;

/** 📂️ Whether the File menu holds "Open File…": taking it asks for a file. */
const menuOffers = async (context: Parameters<Scenario["run"]>[0]): Promise<boolean> => {
  const chooser = context.page.waitForEvent("filechooser", {timeout: 10_000}).then(() => true, () => false);
  return await menu(context, "file", OPEN) && await chooser;
};

export const scenario: Scenario = {id: "exchange", title: "Export the document and import it again", async run(context) {
  const all = await entries(context);
  const out = all.find(entry => EXPORT.test(entry.label)), into = all.find(entry => OPEN.test(entry.label));
  context.check("export offered", out, all.map(entry => entry.label).join(", ").slice(0, 300));
  context.check("open file offered", into ?? await menuOffers(context), into?.label ?? "File menu");
  if (!out) return;
  const waiting = context.page.waitForEvent("download", {timeout: 60_000}).catch(() => null);
  await choose(context, EXPORT);
  await context.page.locator('[role="combobox"][id$=".export-model.arg.format.input"]').first().click({timeout: 10_000}).catch(() => {});
  context.check("export asks for the format", await context.page.getByRole("option", {name: /^JSON$/u}).first().click({timeout: 5000}).then(() => true, () => false));
  await execute(context, "export-model");
  const download = await waiting;
  if (!context.check("export downloads a file", download, download?.suggestedFilename() ?? "no download within 60 s")) return;
  const path = join(context.out, download.suggestedFilename());
  await download.saveAs(path);
  context.check("export is not empty", existsSync(path) && statSync(path).size > 100, `${statSync(path).size} bytes`);
  if (!into) return;
  const refused = await openFile(context, path);
  context.check("exported file opens again", !refused, refused ?? "");
  await context.page.waitForTimeout(5000);
  context.check("imported document opens", await ready(context) && (await panel(context, "artifact")).length > 5);
  await context.shot("imported");
}};
