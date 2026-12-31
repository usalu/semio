import {example, type Context, type Scenario} from "../lib.ts";
import {annual, fresh, language, results, section} from "../files.ts";
import {checkChartTouch} from "../chart-touch.ts";

const surface = (context: Context, id: string) => context.page.locator(`[data-surface-id*="energy.results.${id}"]`).first();
const slider = (context: Context, id: string) => surface(context, id).locator("[data-chart-readout]");
const spoken = (context: Context, id: string): Promise<string> => slider(context, id).getAttribute("aria-valuetext", {timeout: 3000}).then((text: string | null) => text ?? "", () => "");

/** 🖱️ Moves the pointer over the plot until a readout tip shows; returns its text. */
async function hover(context: Context, id: string): Promise<string> {
  const box = await surface(context, id).boundingBox().catch(() => null);
  if (!box) return "";
  for (const height of [0.72, 0.6, 0.5, 0.4]) {
    await context.page.mouse.move(box.x + box.width * 0.5, box.y + box.height * height);
    const tip = await surface(context, id).locator("[data-chart-readout-tip]").innerText({timeout: 1000}).catch(() => "");
    if (tip) return tip;
  }
  return "";
}

export const scenario: Scenario = {id: "chart-hover", title: "Charts: nearest value by pointer, keyboard and candidate touch, English and German", async run(context) {
  const touchCandidate = Boolean(context.candidate) && context.page.context().browser()?.browserType().name() === "chromium";
  await fresh(context);
  context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null);
  if (!context.check("results tab", await results(context))) return;
  if (!context.check("annual run", await annual(context))) return;
  await results(context);

  context.check("monthly section", await section(context, /^Monthly end use$/u));
  context.pending("monthly slider", await slider(context, "monthly-chart").count() === 1);
  const tip = await hover(context, "monthly-chart");
  context.pending("hover reads a month with its unit", /[A-Z][a-z]{2}: [\d.]+ kWh$/u.test(tip), tip);
  if (await slider(context, "monthly-chart").count()) {
    await slider(context, "monthly-chart").focus();
    const first = await spoken(context, "monthly-chart");
    await context.page.keyboard.press("ArrowRight");
    const second = await spoken(context, "monthly-chart");
    context.pending("arrow walks to the next month", /Jan: /u.test(first) && /Feb: /u.test(second), `${first} -> ${second}`);
    await context.page.keyboard.press("End");
    context.pending("end reaches December", /Dec: /u.test(await spoken(context, "monthly-chart")));
    await context.shot("chart-hover-monthly");
  }
  if (touchCandidate) await checkChartTouch(context, "en");
  await section(context, /^Hourly values$/u);
  const hourly = await hover(context, "hourly-chart");
  context.pending("hourly hover reads date, hour and unit", /\d{1,2} [A-Z][a-z]{2} \d{2}:00: -?[\d.]+ kW$/u.test(hourly), hourly);

  context.check("German", await language(context, "de"));
  await results(context);
  context.check("monthly section in German", await section(context, /^Monatsverbrauch$/u));
  const label = await slider(context, "monthly-chart").getAttribute("aria-label", {timeout: 3000}).catch(() => "");
  context.pending("German slider name", /^Werte des Diagramms „/u.test(label ?? ""), label ?? "");
  if (touchCandidate) await checkChartTouch(context, "de");
  context.check("English again", await language(context, "en"));
}};
