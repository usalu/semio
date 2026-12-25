import {join} from "node:path";
import {boot, click, example, fill, select, shows, start, until, COMPLETE, INSPECTOR, MOD, type Context, type Scenario} from "../lib.ts";
import {ANY, blur, command, undo} from "../model.ts";

const SOURCES = [
  {name: "heating design", id: "energy-weather-heating-design-day", label: /Heating design condition|Heizauslegung/u},
  {name: "cooling design", id: "energy-weather-cooling-design-day", label: /Cooling design condition|Kühlauslegung/u},
  {name: "synthetic climate", id: "energy-weather-synthetic-test-climate", label: /Synthetic test climate|Synthetisches Testklima/u},
  {name: "Denver TMY3", id: "energy-weather-denver-tmy3", label: /Denver TMY3/u},
];
const NONE = /No weather source selected|Keine Wetterquelle gewählt/u;
const REQUIRED = /A weather source is required|ist eine Wetterquelle nötig/u;
const REFUSAL = /Choose a weather source before running|Vor der Simulation eine Wetterquelle wählen/u;

const window = (context: Context) => context.page.locator('[data-surface-id*="energy.simulation"]').first();
const node = (context: Context, key: string) => context.page.locator(`[id$="${key}"]`).first();
const read = async (context: Context, key: string): Promise<string> => await node(context, key).count() ? (await node(context, key).innerText()).trim() : "";
const gone = (context: Context, key: string) => until(async () => !await node(context, key).count(), 30_000, 200);
const unfold = async (context: Context) => {
  await window(context).waitFor({state: "visible", timeout: 30_000});
  for (const key of ["energy-simulation-live-region", "energy-settings", "energy-weather-preview"]) {
    if (await node(context, key).count() && await node(context, key).getAttribute("data-state") === "closed") await node(context, key).click();
  }
};
const press = async (context: Context, key: string) => {
  await unfold(context);
  if (!await node(context, key).count()) return false;
  return node(context, key).click({timeout: 8000}).then(() => true, () => false);
};
const chosen = async (context: Context, pattern: RegExp) => until(async () => {
  await unfold(context);
  return pattern.test(await read(context, "energy-setting-weather"));
}, 30_000, 200);
const finish = async (context: Context, label: string) => {
  const began = performance.now();
  await start(context);
  const complete = await until(async () => {
    await unfold(context);
    return COMPLETE.test(await read(context, "energy-result"));
  }, 900_000, 500);
  if (context.check(`${label} run completes`, complete)) context.measure(`${label} run`, performance.now() - began);
  if (!complete) return context.page.keyboard.press(MOD + "+.");
  await context.shot(label.replace(/\s+/gu, "-"));
  await blur(context);
  await context.page.keyboard.press(MOD + "+Shift+Enter");
  await context.page.waitForTimeout(1000);
};

export const scenario: Scenario = {id: "weather", title: "Every weather choice, refusal, outdated results and rerun", async run(context) {
  await boot(context);
  if (!context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  await unfold(context);
  context.check("example links Denver weather", await chosen(context, /Denver TMY3/u), await read(context, "energy-setting-weather"));
  context.check("clear the weather source", await press(context, "energy-weather-clear"));
  context.check("no source is shown", await chosen(context, NONE), await read(context, "energy-setting-weather"));
  context.check("requirement is announced", REQUIRED.test(await read(context, "energy-weather-required")) || Boolean(await node(context, "energy-results-outdated").count()));
  context.check("no preview without weather", !await node(context, "energy-weather-preview").count());
  await start(context);
  context.check("run without weather is refused", await shows(context, REFUSAL, 30_000));
  await unfold(context);
  context.check("refused run has no result", !COMPLETE.test(await read(context, "energy-result")), await read(context, "energy-result"));
  await context.shot("refused");
  await undo(context);
  context.check("undo restores the weather link", await chosen(context, /Denver TMY3/u));

  for (const [index, source] of SOURCES.entries()) {
    context.check(`choose ${source.name}`, await press(context, source.id));
    if (!context.check(`${source.name} is selected`, await chosen(context, source.label), await read(context, "energy-setting-weather"))) continue;
    context.check(`${source.name} row marked`, /\((selected|gewählt)\)/u.test(await read(context, source.id)), await read(context, source.id));
    context.check(`${source.name} preview`, await node(context, "energy-weather-preview").count());
    if (index > 0) context.check(`${source.name} marks earlier results outdated`, await node(context, "energy-results-outdated").count(), await read(context, "energy-results-outdated"));
    await finish(context, source.name);
    await unfold(context);
    context.check(`${source.name} recorded on the run`, source.label.test(await read(context, "energy-run-weather")), await read(context, "energy-run-weather"));
    context.check(`${source.name} results are current`, await gone(context, "energy-results-outdated"));
  }

  context.check("model edit", await select(context, "zone", /zone|zon/iu) !== null && await fill(context, "zone.multiplier.input", "2"));
  const outdated = await until(async () => {await unfold(context); return await read(context, "energy-results-outdated");}, 30_000, 200);
  context.check("model edit marks results outdated", outdated && /model or weather|Modell oder Wetter/u.test(outdated.value), outdated?.value ?? "");
  context.check("run again offered", await node(context, "energy-results-rerun").count());
  const began = performance.now();
  context.check("run again", await press(context, "energy-results-rerun"));
  context.check("run again clears the marker", await gone(context, "energy-results-outdated"));
  context.check("run again completes", await until(async () => {await unfold(context); return COMPLETE.test(await read(context, "energy-result"));}, 900_000, 500));
  context.measure("run again", performance.now() - began);

  context.check("change run settings", await command(context, "set-simulation-settings", {zoneTimestepMinutes: "30", systemTimestepMinutes: "30", warmupDays: "7"}));
  context.check("settings change marks results outdated", await until(async () => {await unfold(context); return /run settings|Laufeinstellungen/u.test(await read(context, "energy-results-outdated"));}, 30_000, 200), await read(context, "energy-results-outdated"));

  const address = node(context, "energy-weather-address-input");
  if (context.check("artifact address field", await address.count())) {
    await address.fill("not an artifact address");
    await address.press("Enter");
    context.check("invalid address is refused", await chosen(context, /Denver TMY3/u));
  }
  const chooser = context.page.waitForEvent("filechooser", {timeout: 20_000}).catch(() => null);
  context.check("import row", await press(context, "energy-weather-import"));
  const picked = await chooser;
  if (context.check("import asks for an EPW file", picked)) {
    await picked.setFiles(join(ANY, "🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw"));
    await context.page.waitForTimeout(8000);
    await context.shot("imported-epw");
    context.check("imported file leaves no fault", !await context.page.locator(`[data-semio-window-fault], [id*="${INSPECTOR}"] [role="alert"]`).count());
  }
  await click(context, "framework.panel.artifact");
  await boot(context);
}};
