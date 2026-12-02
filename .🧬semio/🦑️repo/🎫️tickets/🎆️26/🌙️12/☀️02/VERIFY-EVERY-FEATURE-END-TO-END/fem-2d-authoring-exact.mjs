import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const [action, url = APPS["2d"].url] = process.argv.slice(2);
assert.ok(["bar", "region", "region-default", "region-too-fine"].includes(action));
const app = { ...APPS["2d"], url };
const output = fileURLToPath(new URL(`./🗑️generated/fem-2d-authoring-exact-${action}-${new URL(url).port}`, import.meta.url));
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out: output, shots: output });
try {
  await ctx.init();
  await ctx.boot(180000);
  const isBar = action === "bar";
  const tooFine = action === "region-too-fine";
  const group = isBar ? "Elements" : "Regions";
  const originalCount = await ctx.groupCount(group);
  const previous = await ctx.entityIds(group);
  const args = isBar
    ? { start: "n1", end: "n2", materialId: "steel", sectionId: await ctx.refId("Sections") }
    : { x: 20, y: 20, width: 4, height: 4, materialId: "steel", thickness: 0.2, ...(action === "region" ? { meshSize: 1.5 } : tooFine ? { meshSize: 1 } : {}) };
  assert.ok(originalCount > 0 && (!isBar || args.sectionId));
  if (tooFine) {
    const notice = ctx.page.locator('[data-notice-code="fem2d.region.mesh-size-capacity"]');
    await ctx.runAction("addRegion", args);
    const alert = await notice.textContent({ timeout: 30000 });
    assert.match(alert, /mesh size of 1 is too fine for this region/i);
    assert.deepEqual(await ctx.entityIds(group), previous);
    assert.equal(await ctx.groupCount(group), originalCount);
    console.log(JSON.stringify({ action, before: originalCount, after: await ctx.groupCount(group), alert }));
  } else {
    const added = await ctx.runAction(isBar ? "addBar" : "addRegion", args, {
      verify: { pre: async () => originalCount, post: async count => (await ctx.groupCount(group)) === count + 1 },
      timeout: 35000,
    });
    const after = await ctx.groupCount(group);
    console.log(JSON.stringify({ action, args, before: originalCount, after, result: added.observed, consoleReport: ctx.consoleSince(0) }));
    assert.ok(added.pass, added.observed);
    assert.equal(after, originalCount + 1);
    if (!isBar) {
      await ctx.panel("Artifact", true);
      await ctx.expandGroup(group);
      const selected = await ctx.selectRow(/· Region ·/iu);
      if (!selected.ok) console.log((await ctx.aria()).split("\n").filter(line => /region|points/i.test(line)).join("\n"));
      assert.ok(selected.ok, selected.why);
      const newRegion = (await ctx.selection()).id;
      assert.ok(newRegion && newRegion !== "r1" && !previous.includes(newRegion), "new region has its own ID");
      const field = await ctx.field("Mesh Size", ["region.mesh-size"]);
      assert.ok(field, "new region reports its mesh size");
      const meshSize = Number(await ctx.readField(field));
      assert.ok(args.meshSize === undefined ? meshSize >= 1.4 && meshSize < 1.5 : meshSize === args.meshSize, `mesh size ${meshSize}`);
      console.log(JSON.stringify({ newRegion, meshSize }));
    }
  }
  assert.equal(ctx.consoleSince(0).fatal, 0, "no fatal browser errors");
} finally {
  await browser.close();
}
