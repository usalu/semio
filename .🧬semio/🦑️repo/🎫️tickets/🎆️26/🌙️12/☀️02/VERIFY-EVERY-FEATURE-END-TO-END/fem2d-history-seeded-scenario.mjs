import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";
import { browser, context, currentLocale, page } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/📦️packages/🟦️typescript/🧪️testing/🧠️state/🟦️.ts";
import { verdict, verdicts } from "../../../../../../../🧰️framework/🔨️modules/⏪️time-travel/🧪️testing/🧾️report/🟦️.ts";

const preview = "http://127.0.0.1:6238";
const required = [
  "u2-two-mutation-rows-without-editor-knowledge",
  "u3-edit-opens-an-editor-with-contract-controls",
  "u4-changing-one-input-is-acknowledged-as-a-draft",
  "u5-accept-replays-to-a-review-and-blockers-resolve",
  "u6-finalize-offers-overwrite-and-new-alternative-and-overwrites",
  "u6-second-edit-finalizes-as-a-named-new-alternative",
  "u6-new-alternative-preserves-and-switches-the-previous-head",
  "u7-withdraw-then-restore-then-exit-leaves-zero-trace",
];

export const timeTravelScenarioV1 = {
  variant: "fem2d",
  defaultServes: { react: preview, wgpu: "http://127.0.0.1:6186" },
  bootWindowPrefix: "fem2d",
  desktopBootWindows: 2,
  editorNumbers: [],
  paletteQuery: { en: "region", de: "Gebiet" },
  stepNumbers: [],
  order: [],
  steps: {},
  context: () => ({}),
  async prepare(state) {
    assert.equal(currentLocale, "en");
    const output = fileURLToPath(new URL("./🗑️generated/fem2d-history-seeded/seed/", import.meta.url));
    await mkdir(output, { recursive: true });
    const ctx = new Ctx({ ...APPS["2d"], url: page.url() }, browser, { shots: output, out: output });
    ctx.page = page;
    ctx.context = context;
    page.on("console", message => ctx.logs.push({ type: message.type(), text: message.text() }));
    page.on("pageerror", error => ctx.logs.push({ type: "pageerror", text: String(error) }));
    const watchWorker = worker => worker.on("console", message => ctx.logs.push({ type: message.type(), text: "[worker] " + message.text() }));
    page.workers().forEach(watchWorker);
    page.on("worker", watchWorker);
    await ctx.openWorkbench();
    let readiness;
    const ready = await ctx.until(async () => (await page.locator('[data-slot="window"]').count()) >= 2 && (readiness = await ctx.bootState()).ready, 180000, 1000);
    assert.ok(ready >= 0, "FEM editor did not become ready: " + JSON.stringify(readiness));
    const before = await ctx.groupCount("Regions");
    assert.ok(before > 0);
    for (const x of [20, 28]) {
      const expected = before + (x === 20 ? 1 : 2);
      const result = await ctx.runAction("addRegion", { x, y: 20, width: 4, height: 4, materialId: "steel", thickness: 0.2, meshSize: 1.5 }, {
        verify: { pre: async () => expected - 1, post: async count => (await ctx.groupCount("Regions")) === count + 1 },
        timeout: 180000,
      });
      console.log(JSON.stringify({ seedAction: x, url: page.url(), result, regions: await ctx.groupCount("Regions"), alerts: await ctx.alerts(), console: ctx.logs.filter(row => /error|refus|invalid|fail/i.test(row.type + " " + row.text)).slice(-20) }));
      assert.ok(result.pass, result.observed);
      assert.equal(await ctx.groupCount("Regions"), expected);
    }
    state.seed = { before, after: await ctx.groupCount("Regions") };
    return null;
  },
  async beforeStep() {},
  async afterSteps(state) {
    const actual = verdicts.filter(row => row.locale === currentLocale);
    for (const name of required) {
      const step = actual.find(row => row.name === name);
      verdict("fem2d-required-" + name, step?.ok === true, { observed: step?.ok ?? null, seed: state.seed });
    }
  },
  async diagnostics() { return {}; },
  async exploreInventory() { return {}; },
};
