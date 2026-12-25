import {boot, memory, ready, type Scenario} from "../lib.ts";

export const scenario: Scenario = {id: "boot", title: "Cold load of the editor", async run(context) {
  const elapsed = await boot(context);
  if (context.check("ready", elapsed !== null, "shell ready with a mounted surface")) context.measure("cold boot", elapsed!);
  await context.page.waitForTimeout(3000);
  const surfaces = await context.page.evaluate(() => [...document.querySelectorAll("[data-surface-id]")].map(element => element.getAttribute("data-surface-id")));
  context.check("model window", surfaces.some((id: string) => id.includes("energy.model.3d")), surfaces.join(", "));
  await context.shot("loaded");
  await memory(context, "after boot");
  const start = performance.now();
  await context.page.reload({waitUntil: "domcontentloaded"});
  if (context.check("warm ready", await ready(context))) context.measure("warm boot", performance.now() - start);
}};
