import {example, MOD, type Context, type Scenario} from "../lib.ts";
import {annual, control, fresh, results, section, table} from "../files.ts";
import {blur} from "../model.ts";
import {witnessCadence} from "../results-cadence.ts";
import {witnessOutputAuthoring} from "../output-authoring.ts";

const press = (context: Context, key: string): Promise<boolean> => context.page.locator(control(key)).first().click({timeout: 8000}).then(() => true, () => false);

/** 🔁️ Operates the results window while the next simulation runs: sections, periods, keeping and discarding runs. */
export const scenario: Scenario = {id: "resultsrun", title: "Results window during a simulation", async run(context) {
  await fresh(context);
  await context.page.waitForTimeout(Number(process.env.ENERGY_WAIT ?? 0));
  await example(context, /bestest[ -]?600\b/iu);
  context.check("first run", await annual(context));
  await results(context);
  await section(context, /^Run comparison$/u);
  await press(context, "discard");
  const rounds: [string, () => Promise<unknown>][] = [
    ["keep", () => press(context, "keep")],
    ["summary", () => section(context, /^Annual summary$/u)],
    ["hourly", () => section(context, /^Hourly values$/u)],
    ["comparison", () => section(context, /^Run comparison$/u)],
    ["keep again", () => press(context, "keep")],
    ["discard", () => press(context, "discard")],
  ];
  for (const [name, act] of rounds) {
    const before = context.errors.length;
    await blur(context);
    await context.page.keyboard.press(MOD + "+Enter");
    await context.page.waitForTimeout(1200);
    const acted = await act();
    await context.page.waitForTimeout(12_000);
    const dead = context.errors.slice(before).filter(error => /InvariantViolated|dead|panic|terminal/u.test(error));
    context.check(`${name} during a run`, acted && !dead.length, dead.join(" ; ").slice(0, 300));
    if (dead.length) return;
  }
  context.check("results still shown", await table(context));
  await witnessCadence(context);
  await witnessOutputAuthoring(context);
}};
