import {example, memory, shows, start, weather, ABORTED, COMPLETE, DENVER, MODEL, MOD, type Scenario} from "../lib.ts";

export const scenario: Scenario = {id: "run", title: "Cancel a run, complete annual runs, show results", async run(context) {
  context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null);
  context.check("weather choice in the simulation window", await context.page.locator(`[id$="/${DENVER}"]`).count(), "rows outside the tree section are not rendered");
  context.check("weather selected", await weather(context));
  await start(context);
  context.check("run starts", await shows(context, /(Run|Lauf): [^\n]*Generation/u, 30_000));
  await context.page.keyboard.press(MOD + "+.");
  context.check("cancel", await shows(context, ABORTED, 30_000));
  await context.shot("cancelled");
  await context.page.keyboard.press("Escape");
  for (const [name, pattern] of [["600", /bestest[ -]?600\b/iu], ["900", /bestest[ -]?900\b/iu]] as const) {
    await example(context, pattern);
    const meshes = () => context.page.evaluate((selector: string) => ["data-meshes-json", "data-instances-json"].map(name => document.querySelector(selector)?.getAttribute(name) ?? "").join(), MODEL);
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
