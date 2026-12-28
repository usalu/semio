import {annual, resultsExample} from "../files.ts";
import {memory, start, until, weather, ABORTED, DENVER, MODEL, MOD, type Scenario} from "../lib.ts";

const ACTIVE = /^(Starting|Running|Wird gestartet|Läuft)\b/u;

export const scenario: Scenario = {id: "run", title: "Cancel a run, complete annual runs, show results", async run(context) {
  if (!context.check("600 loaded", await resultsExample(context, "600"))) return;
  context.check("weather choice in the simulation window", await context.page.locator(`[id$="/${DENVER}"]`).count(), "rows outside the tree section are not rendered");
  if (!context.check("weather selected", await weather(context))) return;
  const identity = context.page.locator('[id$="energy-run"]').first();
  const region = context.page.locator('[id$="energy-simulation-live-region"]').first();
  const runId = () => identity.innerText({timeout: 500}).catch(() => "");
  const runState = () => region.innerText({timeout: 500}).catch(() => "");
  const previous = await runId();
  await start(context);
  const running = await until(async () => {
    const id = await runId();
    return id && id !== previous && ACTIVE.test(await runState()) ? id : null;
  }, 30_000, 50);
  context.check("a new run starts", running);
  if (running) {
    await context.page.keyboard.press(MOD + "+.");
    context.check("the same run acknowledges cancellation", await until(async () => await runId() === running.value && ABORTED.test(await runState()), 30_000, 100));
  }
  await context.shot("cancelled");
  await context.page.keyboard.press("Escape");
  for (const name of ["600", "900"] as const) {
    if (!context.check(`${name} model ready`, await resultsExample(context, name))) return;
    const meshes = () => context.page.evaluate((selector: string) => ["data-meshes-json", "data-instances-json"].map(name => document.querySelector(selector)?.getAttribute(name) ?? "").join(), MODEL);
    const before = await meshes();
    const began = performance.now();
    const complete = await annual(context);
    if (context.check(`annual ${name} completes`, complete)) context.measure(`annual simulation BESTEST ${name}`, performance.now() - began);
    await context.page.waitForTimeout(3000);
    const body = await context.page.locator("body").innerText();
    context.check(`${name} meters shown`, /(Heating|Heizen)\D{0,40}\d/u.test(body) && /(Cooling|Kühlen)\D{0,40}\d/u.test(body), (body.match(/(?:Heating|Cooling)[^\n]{0,60}/gu) ?? []).slice(0, 4).join(" ; "));
    context.check(`${name} 3d colours results`, await meshes() !== before);
    await context.shot("results-" + name);
    await memory(context, "after annual " + name);
    await context.page.keyboard.press(MOD + "+Shift+Enter");
    await context.page.waitForTimeout(1000);
    await context.page.keyboard.press("Escape");
  }
}};
