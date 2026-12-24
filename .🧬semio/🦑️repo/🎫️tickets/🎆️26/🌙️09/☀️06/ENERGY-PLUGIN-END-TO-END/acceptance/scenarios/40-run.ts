import {example, memory, shows, start, ABORTED, COMPLETE, MOD, type Scenario} from "../lib.ts";

export const scenario: Scenario = {id: "run", title: "Cancel a run, complete annual runs, show results", async run(context) {
  context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null);
  await start(context);
  context.check("run starts", await shows(context, /energy simulation|quality tiers|Run:|final result/iu, 30_000));
  await context.page.keyboard.press(MOD + "+.");
  context.check("cancel", await shows(context, ABORTED, 30_000));
  await context.shot("cancelled");
  await context.page.keyboard.press("Escape");
  for (const [name, pattern] of [["600", /bestest[ -]?600\b/iu], ["900", /bestest[ -]?900\b/iu]] as const) {
    await example(context, pattern);
    const meshes = () => context.page.evaluate(() => document.querySelector('[data-surface-id*="energy.model.3d"]')?.getAttribute("data-meshes-json") ?? "");
    const before = await meshes();
    const began = performance.now();
    await start(context);
    const complete = await shows(context, COMPLETE, 600_000);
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
