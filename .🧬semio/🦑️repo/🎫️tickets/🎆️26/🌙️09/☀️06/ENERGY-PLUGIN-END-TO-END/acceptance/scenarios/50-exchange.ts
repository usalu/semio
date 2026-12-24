import {existsSync, statSync} from "node:fs";
import {join} from "node:path";
import {panel, ready, type Context, type Scenario} from "../lib.ts";

const entries = async (context: Context): Promise<{menu: string; label: string}[]> => {
  const found: {menu: string; label: string}[] = [];
  const menus: string[] = await context.page.evaluate(() => [...document.querySelectorAll('[id^="ui.menuBar."]')].map(element => element.id));
  for (const menu of menus) {
    await context.page.locator(`[id="${menu}"]`).click().catch(() => {});
    await context.page.waitForTimeout(400);
    for (const label of await context.page.getByRole("menuitem").allInnerTexts()) found.push({menu, label: label.split("\n")[0]!.trim()});
    await context.page.keyboard.press("Escape");
  }
  return found;
};
const choose = async (context: Context, entry: {menu: string; label: string}) => {
  await context.page.locator(`[id="${entry.menu}"]`).click();
  await context.page.getByRole("menuitem", {name: entry.label}).first().click({timeout: 5000});
};

export const scenario: Scenario = {id: "exchange", title: "Export the document and import it again", async run(context) {
  const all = await entries(context);
  const out = all.find(entry => /export|save a copy|download/iu.test(entry.label)), into = all.find(entry => /import|open…|open file|open\.\.\./iu.test(entry.label));
  context.check("export offered", out, all.map(entry => entry.label).join(", ").slice(0, 300));
  context.check("import offered", into, into?.label ?? "");
  if (!out) return;
  const waiting = context.page.waitForEvent("download", {timeout: 60_000}).catch(() => null);
  await choose(context, out);
  await context.page.getByRole("button", {name: /^(export|save|download)$/iu}).first().click({timeout: 3000}).catch(() => {});
  const download = await waiting;
  if (!context.check("export downloads a file", download, download?.suggestedFilename() ?? "no download within 60 s")) return;
  const path = join(context.out, download.suggestedFilename());
  await download.saveAs(path);
  context.check("export is not empty", existsSync(path) && statSync(path).size > 100, `${statSync(path).size} bytes`);
  if (!into) return;
  const chooser = context.page.waitForEvent("filechooser", {timeout: 20_000}).catch(() => null);
  await choose(context, into);
  const picked = await chooser;
  if (!context.check("import asks for a file", picked)) return;
  await picked.setFiles(path);
  await context.page.waitForTimeout(5000);
  context.check("imported document opens", await ready(context) && (await panel(context, "artifact")).length > 5);
  await context.shot("imported");
}};
