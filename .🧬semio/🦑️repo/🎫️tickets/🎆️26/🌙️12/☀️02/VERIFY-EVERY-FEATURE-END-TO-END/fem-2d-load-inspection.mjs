import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const url = process.argv[2] ?? APPS["2d"].url;
const app = { ...APPS["2d"], url };
const output = fileURLToPath(new URL(`./🗑️generated/fem-2d-load-inspection-${new URL(url).port}`, import.meta.url));
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out: output, shots: output });
try {
  await ctx.init();
  await ctx.boot(180000);
  const member = /N\/m @ e5\b/u;
  const added = await ctx.runAction("addMemberUdl", { elementId: "e5", wx: 0, wy: -1500, caseId: "dead" });
  assert.ok(added.pass, added.observed);
  await ctx.panel("Artifact", true);
  await ctx.expandGroup("Load Cases");
  await ctx.openCases();
  const changed = await ctx.editField(member, "Wy", { keys: ["load.wy"], value: -2200, group: "Load Cases" });
  assert.ok(changed.pass, changed.observed);
  const readWeight = async () => {
    const field = await ctx.field("Self Weight", ["load-case.self-weight"]);
    assert.ok(field, "load-case self weight control is present");
    return await ctx.readField(field);
  };
  assert.ok((await ctx.selectRow(app.rows.loadCase, { group: "Load Cases" })).ok, "dead case selected");
  const originalWeight = await readWeight();
  const toggled = await ctx.editField(app.rows.loadCase, "Self Weight", { keys: ["load-case.self-weight"], stay: true });
  assert.ok(toggled.pass, toggled.observed);
  assert.equal(await readWeight(), originalWeight === "true" ? "false" : "true");
  assert.ok((await ctx.selectRow(member, { group: "Load Cases" })).ok, "same member load reselected");
  assert.equal(Number(await ctx.readField(await ctx.field("Wy", ["load.wy"]))), -2200);
  assert.ok(await ctx.solved(150000) >= 0, "latest loaded model converges");
  assert.equal(ctx.consoleSince(0).fatal, 0, "no fatal browser errors");
  console.log(JSON.stringify({ added: added.observed, changed: changed.observed, selfWeight: toggled.observed, caption: await ctx.caption() }));
} finally {
  await browser.close();
}
