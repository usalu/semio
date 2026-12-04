import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";
import { browser, context, currentLocale, page } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/📦️packages/🟦️typescript/🧪️testing/🧠️state/🟦️.ts";
import { timeTravelScenarioV1 as seeded2d } from "./fem2d-history-seeded-scenario.mjs";
import { finalizingHistoryScenario } from "./fem2d-history-finalize-scenario.mjs";

const seeded3d = {
  ...seeded2d,
  variant: "fem3d",
  defaultServes: { react: "http://127.0.0.1:6239", wgpu: "http://127.0.0.1:6187" },
  bootWindowPrefix: "fem3d",
  desktopBootWindows: 2,
  paletteQuery: { en: "solid", de: "Körper" },
  async prepare(state) {
    assert.equal(currentLocale, "en");
    const output = fileURLToPath(new URL("./🗑️generated/fem3d-history-seeded/seed/", import.meta.url));
    await mkdir(output, { recursive: true });
    const ctx = new Ctx({ ...APPS["3d"], url: page.url() }, browser, { shots: output, out: output });
    ctx.page = page;
    ctx.context = context;
    await ctx.openWorkbench();
    const before = await ctx.groupCount("Solids");
    assert.ok(before >= 1);
    const material = await ctx.refId("Materials", 0);
    assert.ok(material);
    for (const [index, x] of [20, 28].entries()) {
      const expected = before + index + 1;
      const result = await ctx.runAction("addSolid", {
        x, y: 0, "width|dx|sizeX|lx": 3, "depth|dy|sizeY|ly": 3,
        "height|thickness|dz": 0.3, "materialId|material": material,
      }, {
        verify: { pre: async () => expected - 1, post: async count => (await ctx.groupCount("Solids")) === count + 1 },
        timeout: 120000,
      });
      assert.ok(result.pass, result.observed);
      assert.equal(await ctx.groupCount("Solids"), expected);
    }
    state.seed = { before, after: await ctx.groupCount("Solids") };
    return null;
  },
};

export const timeTravelScenarioV1 = finalizingHistoryScenario(seeded3d, {
  item: "solid",
  creationLabel: "Create solid ",
  inputLabel: "Solid · Name",
  verdictPrefix: "fem3d",
});
