/** 🏛️ The five faults a static site already had, checked on the exported folder: documents kept by the service worker, folders with content hashes,
 * the example saved only once loaded, undo after a reload, and a start that says so and tries again when a file breaks off. */
import {boot, fill, ready, rows, select, until, value, ARTIFACT, MOD, type Context, type Scenario, panel} from "../lib.ts";

const NAME = "zone.name.input", renamed = "Kept zone";
const listed = async (context: Context, name: string): Promise<boolean> => (await rows(context, ARTIFACT)).some(row => row.text.includes(name));
const worker = (context: Context): Promise<boolean> => context.page.evaluate(() => Boolean(navigator.serviceWorker?.controller));

export const scenario: Scenario = {id: "site", title: "What a static host must not lose", async run(context) {
  const origin = new URL(context.url).origin;
  if ((await context.page.request.get(origin + "/release.json")).status() !== 200) {context.pending("an exported site is served", false, "no release.json: development server"); return;}
  context.check("boots", await boot(context) !== null);
  context.check("a service worker controls the page", await until(() => worker(context), 10_000, 200));
  const release = await (await context.page.request.get(origin + "/release.json")).json() as {trees: string[]};
  context.check("folders carry content hashes", release.trees.length && release.trees.every(tree => /\.[0-9a-f]{16}\/$/u.test(tree)), release.trees.join(" "));
  await context.page.waitForTimeout(3000);
  await boot(context);
  context.check("the example is still there after a reload", await until(async () => (await panel(context, "artifact")).length > 5, 30_000, 200));
  const row = await select(context, "zone", /zone|back|sun/iu);
  if (context.check("zone selected", row !== null, row ?? "no zone")) {
    const original = await value(context, NAME) ?? "";
    await fill(context, NAME, renamed);
    context.check("edit applies", await until(() => listed(context, renamed), 30_000, 100));
    await context.page.waitForTimeout(3000);
    await boot(context);
    context.check("the edit survives a reload", await until(() => listed(context, renamed), 30_000, 200));
    await context.page.keyboard.press(MOD + "+z");
    context.check("undo after a reload", await until(async () => !await listed(context, renamed) && await listed(context, original), 15_000, 100));
  }
  const before = context.errors.length;
  await context.page.evaluate(async () => {await caches.delete("semio-site-release");});
  await context.page.request.get(origin + "/__break?part=_component.js");
  await context.page.reload({waitUntil: "domcontentloaded"});
  const again = context.page.getByRole("button", {name: /Try again|Erneut versuchen/u});
  if (context.check("a broken file is said and offers to try again", await again.waitFor({timeout: 60_000}).then(() => true, () => false))) {
    await again.click();
    context.check("it starts after trying again", await ready(context));
  }
  context.errors.splice(before, Infinity, ...context.errors.slice(before).filter(error => !/loading broke off/u.test(error)));
}};
