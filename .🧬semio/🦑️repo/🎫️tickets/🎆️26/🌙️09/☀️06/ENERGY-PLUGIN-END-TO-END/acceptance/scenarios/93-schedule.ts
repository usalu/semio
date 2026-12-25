/** 📈️ Wave A row 10: a selected schedule shows its daily profile as a chart in the inspector. */
import {panel, until, type Context, type Scenario} from "../lib.ts";
import {german, load, open, press} from "./90-weather.ts";

const DAILY = /daily|constant|tages|konstant/iu;
const SURFACE = '[data-ui-node-key="energy-model-inspection.profile.surface"]';
const FIRST_VALUE = '[id$="energy-model-inspection.profile.table.0"]';
const TITLE = {en: /(daily|weekly|annual|time series|constant value) profile/iu, de: /(tages|wochen|jahres|zeitreihen)profil|profil des konstanten werts/iu};

const chart = (context: Context): Promise<string | null> => context.page.evaluate((selector: string) => {
  const found = document.querySelector(selector);
  const box = found?.querySelector("canvas")?.getBoundingClientRect();
  return found && box && box.width > 60 && box.height > 30 ? found.getAttribute("aria-label") : null;
}, SURFACE);

export const scenario: Scenario = {id: "schedule", title: "Schedule profile chart", async run(context) {
  if (!await load(context)) return;
  const listed = await open(context, "schedules");
  const row = listed.find(entry => DAILY.test(entry.text)) ?? listed[0];
  if (!context.check("schedule listed", row, listed.map(entry => entry.text).join("; ").slice(0, 200))) return;
  context.check("keyboard selects the schedule", await press(context, `[id="${row!.id}"]`));
  await panel(context, "inspection");
  const drawn = await until(() => chart(context), 10_000, 200);
  context.pending("profile chart shown", drawn, drawn?.value?.slice(0, 160) ?? "no chart in the inspector");
  context.pending("chart is named in English", drawn && TITLE.en.test(drawn.value!));
  context.pending("values are listed as text", await until(async () => /\d/u.test(await context.page.locator(FIRST_VALUE).first().innerText({timeout: 1000})), 5000, 200));
  const slider = context.page.locator(`${SURFACE} [data-chart-readout]`).first();
  const spoken = await slider.focus({timeout: 3000}).then(() => slider.getAttribute("aria-valuetext"), () => null);
  context.pending("chart values are read by keyboard", /(\d{2}:00|\d h|[A-Z][a-z]{2} \d{1,2}).*: -?[\d.]+$/u.test(spoken ?? ""), spoken ?? "no readout slider");
  await context.shot("profile");
  context.pending("chart is named in German", await german(context, async () => {await panel(context, "inspection"); return until(async () => TITLE.de.test(await chart(context) ?? ""), 10_000, 200);}));
}};
