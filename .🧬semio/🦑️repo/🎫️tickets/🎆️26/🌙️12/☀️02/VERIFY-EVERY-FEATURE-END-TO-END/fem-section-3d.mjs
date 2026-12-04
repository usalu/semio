import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const app = { ...APPS["3d"], url: process.argv[2] ?? APPS["3d"].url };
const out = fileURLToPath(new URL("./🗑️generated/fem-3d-section", import.meta.url));
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out, shots: out });
try {
  await ctx.init();
  await ctx.boot(180000);
  const sectionName = "Verification Section";
  const count = await ctx.groupCount("Sections");
  const section = await ctx.runAction("addSection", { name: sectionName, area: 0.01, "iy|i|inertia": 0.00001, iz: 0.00001, j: 0.00001 }, {
    verify: { pre: () => ctx.groupCount("Sections"), post: async () => await ctx.groupCount("Sections") === count + 1 },
  });
  assert.ok(section.pass, section.observed);
  const edited = await ctx.editField(app.rows.element, "Section", { keys: ["element.section"], value: sectionName, group: "Elements" });
  assert.ok(edited.pass, edited.observed);
  assert.ok((await ctx.selectRow(app.rows.element2, { group: "Elements" })).ok, "different member selected");
  assert.ok((await ctx.selectRow(app.rows.element, { group: "Elements" })).ok, "edited member reselected");
  const currentSection = await ctx.field("Section", ["element.section"]);
  assert.ok(currentSection, "section is available after reselection");
  assert.ok(String(await ctx.readField(currentSection)).includes(sectionName), "committed section survives reselection");
  assert.equal(ctx.consoleSince(0).fatal, 0, "no fatal browser errors");
  console.log(edited.observed);
} finally {
  await browser.close();
}
