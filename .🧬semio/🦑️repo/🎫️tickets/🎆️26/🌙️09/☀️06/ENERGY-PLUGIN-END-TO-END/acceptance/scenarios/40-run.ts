import {annualRunIdentity, observeCompletedSimulationMeters, observeSimulationRun, resultsExample} from "../files.ts";
import {memory, start, until, weather, ABORTED, DENVER, MODEL, MOD, type Scenario} from "../lib.ts";

const ACTIVE = /^(Starting|Running|Wird gestartet|Läuft)\b/u;

export const scenario: Scenario = {id: "run", title: "Cancel a run, complete annual runs, show results", async run(context) {
  if (!context.check("600 loaded", await resultsExample(context, "600"))) return;
  context.check("weather choice in the simulation window", await context.page.locator(`[id$="/${DENVER}"]`).count(), "rows outside the tree section are not rendered");
  if (!context.check("weather selected", await weather(context))) return;
  const previous = (await observeSimulationRun(context)).id;
  await start(context);
  const running = await until(async () => {
    const {id, state} = await observeSimulationRun(context);
    return id && id !== previous && ACTIVE.test(state) ? id : null;
  }, 30_000, 50);
  context.check("a new run starts", running);
  if (running) {
    const requested = performance.now();
    await context.page.keyboard.press(MOD + "+.");
    const acknowledged = await until(async () => {
      const {id, state} = await observeSimulationRun(context);
      return id === running.value && ABORTED.test(state);
    }, 30_000, 100);
    if (context.check("the same run acknowledges cancellation", acknowledged)) {
      context.measure("simulation cancellation acknowledged", performance.now() - requested);
    }
  }
  await context.shot("cancelled");
  await context.page.keyboard.press("Escape");
  for (const [name, meterCheck] of [["600", "600 meters belong to the finalized run"], ["900", "900 meters belong to the finalized run"]] as const) {
    if (!context.check(`${name} model ready`, await resultsExample(context, name))) return;
    const meshes = () => context.page.evaluate((selector: string) => ["data-meshes-json", "data-instances-json"].map(name => document.querySelector(selector)?.getAttribute(name) ?? "").join(), MODEL);
    const before = await meshes();
    const began = performance.now();
    const complete = await annualRunIdentity(context);
    if (context.check(`annual ${name} completes`, complete)) context.measure(`annual simulation BESTEST ${name}`, performance.now() - began);
    const meters = complete ? await until(() => observeCompletedSimulationMeters(context, complete), 10_000, 100) : null;
    context.check(meterCheck, meters, meters ? `${complete} · ${meters.value.heating} kWh heating · ${meters.value.cooling} kWh cooling` : "no scoped meters for the finalized run");
    context.check(`${name} 3d colours results`, await until(async () => await meshes() !== before, 10_000, 100));
    await context.shot("results-" + name);
    await memory(context, "after annual " + name);
    await context.page.keyboard.press(MOD + "+Shift+Enter");
    await context.page.waitForTimeout(1000);
    await context.page.keyboard.press("Escape");
  }
}};
