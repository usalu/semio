import {example, MOD, type Scenario} from "../lib.ts";
import {annual} from "../files.ts";
import {blur} from "../model.ts";

/** 🔀️ Changes the example while a run is under way or about to start, without a pause, and expects the plugin to live and the last run to finish. */
export const scenario: Scenario = {id: "switchrun", title: "Changing the example around a run", async run(context) {
  for (let round = 0; round < 8; round++) {
    const before = context.errors.length, pattern = round % 2 ? /bestest[ -]?900\b/iu : /bestest[ -]?600\b/iu;
    await example(context, pattern);
    await blur(context);
    await context.page.keyboard.press(MOD + "+Enter");
    await context.page.waitForTimeout(300 + round * 500);
    const dead = context.errors.slice(before).filter(error => /InvariantViolated|dead|panic|terminal/u.test(error));
    if (!context.check(`round ${round}`, !dead.length, dead[0]?.slice(0, 300) ?? "")) return;
  }
  await example(context, /bestest[ -]?600\b/iu);
  context.check("the last run finishes", await annual(context));
}};
