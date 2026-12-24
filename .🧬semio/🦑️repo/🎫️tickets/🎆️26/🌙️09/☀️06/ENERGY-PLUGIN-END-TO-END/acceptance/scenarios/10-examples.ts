import {example, panel, type Scenario} from "../lib.ts";

export const scenario: Scenario = {id: "examples", title: "Load an example and switch it", async run(context) {
  const first = await example(context, /bestest[ -]?900\b/iu);
  if (context.check("load 900", first !== null)) context.measure("load example BESTEST 900", first!);
  const before = (await panel(context, "artifact")).map(row => row.text).join("|");
  const second = await example(context, /bestest[ -]?600\b/iu);
  if (context.check("switch to 600", second !== null)) context.measure("load example BESTEST 600", second!);
  await context.page.waitForTimeout(2000);
  const after = await panel(context, "artifact");
  context.check("tree lists the model", after.length > 5, `${after.length} rows, changed: ${before !== after.map(row => row.text).join("|")}`);
  await context.shot("600");
}};
