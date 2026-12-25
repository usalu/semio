/** ⏪️ Each edit kind of a served export (a field of the site, a field of a zone, a created zone, a deleted entity) applies, undoes and redoes, and all of
 * them are still there after a reload.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> ; exit 1 with a failed check. */
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {INSPECTOR, ready, until} from "./lib.ts";
import {activate, control, deselect, families, listed, open, pick, redo, undo} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path)), failed = {count: 0};
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "history", failed);
const summary = async (row: string): Promise<string> => {
  await deselect(context);
  return page.evaluate((id: string) => (document.querySelector(`[id$="/energy-model-inspection.summary.${id}"]`)?.textContent ?? "").trim(), row);
};
const field = async (key: string, entity?: string): Promise<string> => {
  if (entity) await pick(context, entity); else await deselect(context);
  const element = await control(context, key);
  return element ? element.inputValue().catch(() => "?") : "no control";
};
const type = async (key: string, value: string, entity?: string) => {
  if (entity) await pick(context, entity); else await deselect(context);
  const element = await control(context, key);
  if (element) {await element.fill(value); await element.press("Enter");}
  await page.waitForTimeout(1500);
};
const reads = async (read: () => Promise<string>, expected: string): Promise<[boolean, string]> => {
  let seen = "";
  const found = await until(async () => (seen = await read()) === expected, 15_000, 500);
  return [Boolean(found), seen];
};
const cycle = async (name: string, read: () => Promise<string>, change: () => Promise<unknown>) => {
  const before = await read();
  await change();
  const changed = await until(async () => {const now = await read(); return now !== before ? now : null;}, 15_000, 500);
  if (!context.check(`${name} applies`, changed, `${before} -> ${changed?.value ?? before}`)) return;
  for (const [step, run, expected] of [["undo", undo, before], ["redo", redo, changed!.value!]] as const) {
    await run(context);
    const [ok, seen] = await reads(read, expected);
    context.check(`${name} ${step}`, ok, `expected ${expected}, sees ${seen}`);
  }
};

await page.goto(context.url);
context.check("starts", await ready(context));
await page.waitForTimeout(5000);
const zone = "energy-model-artifact.zones␟1", window_ = "energy-model-artifact.fenestrations␟";
await cycle("site latitude", () => field("site.latitude.input"), () => type("site.latitude.input", "48"));
await cycle("zone name", () => field("zone.name.input", zone), () => type("zone.name.input", "Renamed", zone));
await cycle("create zone", () => summary("zones"), async () => {await deselect(context); await open(context, INSPECTOR, "add"); await activate(context, INSPECTOR, `${INSPECTOR}.add.zones`);});
const created = (await listed(context, families().find(entry => entry.family === "zones")!)).find(row => row.key !== zone);
if (context.check("the created zone is listed", created)) {
  await cycle("new zone name", () => field("zone.name.input", created!.key), () => type("zone.name.input", "Second", created!.key));
  const offered = async () => {await pick(context, created!.key); return control(context, "actions.delete");};
  await cycle("delete zone", () => summary("zones"), async () => {const remove = await offered(); if (context.check("delete is offered", remove)) await remove!.click();});
}
const kept = {latitude: await field("site.latitude.input"), name: await field("zone.name.input", zone), zones: await summary("zones")};
await page.waitForTimeout(8000);
await page.reload();
context.check("starts after a reload", await ready(context));
await page.waitForTimeout(8000);
for (const [name, read, expected] of [["latitude", () => field("site.latitude.input"), kept.latitude], ["zone name", () => field("zone.name.input", zone), kept.name], ["zones", () => summary("zones"), kept.zones]] as const) {
  const [ok, seen] = await reads(read, expected);
  context.check(`reload keeps the ${name}`, ok, `expected ${expected}, sees ${seen}`);
}
await undo(context);
const [ok, seen] = await reads(() => summary("zones"), kept.zones === "Zones1" ? "Zones2" : "Zones1");
context.check("undo after a reload", ok, `sees ${seen}`);
context.check("no console errors", !context.errors.length, context.errors[0]?.slice(0, 300) ?? "");
await context.shot("end");
await browser.close();
server.close();
console.log(`[history] ${failed.count} failed checks`);
process.exit(failed.count ? 1 : 0);
