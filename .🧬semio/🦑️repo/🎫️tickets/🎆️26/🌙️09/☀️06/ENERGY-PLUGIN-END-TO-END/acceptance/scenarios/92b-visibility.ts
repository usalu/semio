/** 👁️ Wave A row 14: hiding, isolating and showing zones in the 3d window by key and palette. */
import {panel, select, shows, until, boot, MOD, type Context, type Scenario} from "../lib.ts";
import {command as drawCommand, families, listed, pick} from "../model.ts";
import fixture from "../../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";
import {changes, command, german, load, scene, ZONE} from "./90-weather.ts";

const HIDE = {en: /^hide selected zones$/iu, de: /^ausgewählte zonen ausblenden$/iu};
const ISOLATE = {en: /^isolate selected zones$/iu, de: /^ausgewählte zonen isolieren$/iu};
const SHOW = {en: /^show all zones$/iu, de: /^alle zonen einblenden$/iu};
const NOTICE = {en: /\d+ zones? hidden \(Shift\+H shows all\)/u, de: /\d+ Zonen? ausgeblendet \(Umschalt\+H zeigt alle\)/u};

const drawn = async (context: Context): Promise<string> => (JSON.parse(await scene(context, "data-instances-json") || "[]") as {id: string}[]).map(instance => instance.id).sort().join(",");
const key = async (context: Context, chord: string) => {
  await context.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await context.page.keyboard.press(chord);
};
const noticed = async (context: Context, locale: "en" | "de") => shows(context, NOTICE[locale], 10_000);
const gone = async (context: Context) => Boolean(await until(async () => !NOTICE.en.test(await context.page.locator("body").innerText()), 10_000, 200));
const keptModelWindows = async (context: Context): Promise<string> => context.page.evaluate(async () => {
  if (!(await indexedDB.databases()).some(database => database.name === "semio-window-configs")) return "[]";
  return new Promise<string>((resolve, reject) => {
    const opening = indexedDB.open("semio-window-configs");
    opening.onerror = () => reject(opening.error);
    opening.onsuccess = () => {
      const database = opening.result;
      const transaction = database.transaction("configs", "readonly");
      const cursor = transaction.objectStore("configs").openCursor();
      const rows: unknown[] = [];
      cursor.onsuccess = () => {
        const row = cursor.result;
        if (!row) return;
        if (typeof row.key === "string" && row.key.startsWith("document/") && Array.isArray(row.value)) {
          for (const entry of row.value) if (entry.window_kind_id === "energy.model.3d") rows.push([row.key, entry.window_id, Array.from(entry.envelope_pack)]);
        }
        row.continue();
      };
      transaction.oncomplete = () => {database.close(); resolve(JSON.stringify(rows));};
      transaction.onabort = () => {database.close(); reject(transaction.error);};
    };
  });
});
const offered = async (context: Context, label: RegExp) => {
  await context.page.keyboard.press(MOD + "+p");
  await context.page.getByRole("option").first().waitFor({timeout: 5000}).catch(() => {});
  const found = (await context.page.getByRole("option").allInnerTexts()).some((entry: string) => label.test(entry.split("\n")[0]!.trim()));
  await context.page.keyboard.press("Escape");
  return found;
};

export const scenario: Scenario = {id: "visibility", title: "Hide, isolate and show zones", async run(context) {
  if (!await load(context)) return;
  if (!context.check("zone selected", await select(context, "zone", ZONE))) return;
  const all = await drawn(context);
  await key(context, "h");
  const hid = await changes(() => drawn(context), all);
  context.pending("h hides the selected zone", hid, hid ? "" : "hide not mounted");
  context.pending("hidden geometry leaves the pickable instances", hid && (await drawn(context)).length < all.length);
  context.pending("hidden zone stays in the tree", hid && (await panel(context, "artifact")).some(row => ZONE.test(row.text)));
  context.pending("the window says that a zone is hidden", await noticed(context, "en"));
  context.pending("the notice is German", await german(context, () => noticed(context, "de")));
  await context.shot("hidden");
  await key(context, "Shift+H");
  context.pending("shift+h shows all zones", hid && await until(async () => await drawn(context) === all, 10_000, 200) && await gone(context));
  const family = families().find(family => family.family === "zones")!, zone = fixture.offlineReload.zone;
  const before = new Set((await listed(context, family)).map(row => row.id));
  const created = await drawCommand(context, "draw-zone", zone);
  const added = created && await until(async () => (await listed(context, family)).find(row => !before.has(row.id) && row.text.includes(zone.name)), 15_000, 200);
  if (context.check("second zone created", added, added ? added.value!.text : "no matching new zone") && added) {
    if (!context.check("the second zone is selected", await pick(context, added.value!.key))) return;
    const whole = (await until(async () => {const instances = await drawn(context); return instances.length > all.length ? instances : null;}, 10_000, 200))?.value;
    if (!context.check("both zones have geometry before isolation", whole)) return;
    const beforeIsolation = await keptModelWindows(context);
    await key(context, "i");
    const isolated = await until(async () => (await drawn(context)).length < whole!.length, 10_000, 200);
    context.pending("i isolates the selected zone", isolated && await noticed(context, "en"));
    const configKept = await until(async () => {
      const current = await keptModelWindows(context);
      return current !== "[]" && current !== beforeIsolation ? current : null;
    }, 6_000, 200);
    context.pending("isolation updates a kept 3d window config", configKept);
    await context.shot("isolated");
    const kept = await drawn(context);
    await boot(context);
    const reloaded = await until(async () => (await listed(context, family)).some(row => row.text.includes(zone.name)), 12_000, 200);
    context.pending("the second zone survives a reload", reloaded);
    context.pending("hidden zones survive a reload", isolated && reloaded && await noticed(context, "en") && await until(async () => await drawn(context) === kept, 10_000, 200));
    context.pending("show all by palette", isolated && await command(context, SHOW.en) && await gone(context));
  }
  context.pending("visibility commands in the palette", await offered(context, HIDE.en) && await offered(context, ISOLATE.en) && await offered(context, SHOW.en));
  context.pending("visibility commands in German", await german(context, async () => await offered(context, HIDE.de) && await offered(context, ISOLATE.de) && await offered(context, SHOW.de)));
}};
