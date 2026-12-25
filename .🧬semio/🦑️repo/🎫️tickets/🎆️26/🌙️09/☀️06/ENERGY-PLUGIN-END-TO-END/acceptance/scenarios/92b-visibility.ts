/** 👁️ Wave A row 14: hiding, isolating and showing zones in the 3d window by key and palette. */
import {panel, rows, select, shows, until, boot, MOD, type Context, type Scenario, ARTIFACT} from "../lib.ts";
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
  const before = new Set((await panel(context, "artifact")).map(row => row.id));
  await context.page.keyboard.press(MOD + "+Shift+n");
  await context.page.keyboard.press("Enter");
  const added = await until(async () => (await rows(context, ARTIFACT)).find(row => !before.has(row.id)), 15_000, 200);
  if (context.check("second zone created", added, added?.value?.text ?? "no new row")) {
    await context.page.locator(`[id="${added!.value!.id}"]`).first().focus();
    await context.page.keyboard.press("Enter");
    await context.page.waitForTimeout(1000);
    const whole = await drawn(context);
    await key(context, "i");
    const isolated = await changes(() => drawn(context), whole);
    context.pending("i isolates the selected zone", isolated && await noticed(context, "en"));
    await context.shot("isolated");
    const kept = await drawn(context);
    await boot(context);
    context.pending("hidden zones survive a reload", isolated && await noticed(context, "en"), `drawn before ${kept.length} characters`);
    context.pending("show all by palette", isolated && await command(context, SHOW.en) && await gone(context));
  }
  context.pending("visibility commands in the palette", await offered(context, HIDE.en) && await offered(context, ISOLATE.en) && await offered(context, SHOW.en));
  context.pending("visibility commands in German", await german(context, async () => await offered(context, HIDE.de) && await offered(context, ISOLATE.de) && await offered(context, SHOW.de)));
}};
