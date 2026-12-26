/** 🇩🇪 Checks exact German inspector controls and window tabs in a staged site. */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready, until} from "./lib.ts";
import {control, families, listed, pick} from "./model.ts";
import {language} from "./files.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport:{width:1600,height:1000},locale:"en-GB"})).newPage();
const failed = {count:0}, context = siteContext(page, url + "?plugin=energy", work!, "german-inspection", failed);
try {
  await page.goto(context.url); await ready(context); await page.waitForTimeout(5000);
  if (!context.check("switch to German", await language(context, "de"))) throw new Error("German locale was not selected"); await page.keyboard.press("Escape"); await page.waitForTimeout(1000);
  const rows = await listed(context, families().find(family => family.family === "zones")!);
  context.check("zone exists", rows.length > 0);
  if (rows.length) {
    context.check("select exact zone", await pick(context, rows[0]!.key));
    const name = await until(async () => await control(context, "zone.name.input"), 10000, 200);
    context.check("zone name control visible", Boolean(name));
    const inspector = page.locator('[id^="panel:framework.panel.inspection/"]');
    context.check("German zone name label", await inspector.getByText("Bezeichnung", {exact:true}).count() > 0);
    const volume = await control(context, "zone.volume.input");
    context.check("German volume control", Boolean(volume));
    console.log("VOLUME", volume ? await volume.evaluate((element: Element) => element.closest('[data-tree-row-kind]')?.textContent ?? element.parentElement?.textContent) : null);
    context.check("German volume label", await inspector.getByText(/^Volumen(?: \(m³\))?$/u).count() > 0);
  }
  const tabs = await page.getByRole("tab").allTextContents(); console.log("TABS", JSON.stringify(tabs));
  for (const label of ["Modell", "Struktur", "Energiesimulation", "Ergebnisse"]) context.check(`window tab ${label}`, await page.getByRole("tab", {name:label, exact:true}).count() > 0);
  console.log("ERRORS", JSON.stringify(context.errors));
} finally {await browser.close(); server.close();}
process.exit(failed.count ? 1 : 0);
