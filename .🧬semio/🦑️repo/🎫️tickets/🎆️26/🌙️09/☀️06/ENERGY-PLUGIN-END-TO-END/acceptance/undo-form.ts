/** 🪟️ What the inspector shows right after undoing a rename, per family: the form's name field, its value once a moment later and after picking the row again.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {INSPECTOR, ready} from "./lib.ts";
import {activate, control, deselect, families, listed, open, pick, redo, undo} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "undo-form", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(5000);
for (const [family, key] of [["zones", "zone"], ["fenestrations", "fenestration"]] as const) {
  const entry = families().find(row => row.family === family)!, before = await listed(context, entry);
  await deselect(context);
  await open(context, INSPECTOR, "add");
  await activate(context, INSPECTOR, `${INSPECTOR}.add.${family}`);
  await page.waitForTimeout(4000);
  const created = (await listed(context, entry)).find(row => !before.some(old => old.id === row.id));
  if (!created) {console.log("FORM", family, "nothing created"); continue;}
  await undo(context);
  await page.waitForTimeout(4000);
  console.log("FORM", family, "after undo of the create: rows", (await listed(context, entry)).length, "was", before.length);
  await redo(context);
  await page.waitForTimeout(4000);
  console.log("FORM", family, "after redo of the create: rows", (await listed(context, entry)).length);
  await pick(context, created.key);
  const read = async () => {const element = await control(context, `${key}.name.input`); return element ? await element.inputValue().catch(() => "?") : "no form";};
  const original = await read(), element = await control(context, `${key}.name.input`);
  await element.fill("Renamed entry");
  await element.press("Enter");
  await page.waitForTimeout(3000);
  const renamed = await read();
  await undo(context);
  await page.waitForTimeout(6000);
  const after = await read();
  await pick(context, created.key);
  console.log("FORM", family, JSON.stringify({original, renamed, afterUndo: after, pickedAgain: await read(), row: (await listed(context, entry)).find(row => row.id === created.id)?.text ?? "gone"}));
}
await browser.close();
server.close();
