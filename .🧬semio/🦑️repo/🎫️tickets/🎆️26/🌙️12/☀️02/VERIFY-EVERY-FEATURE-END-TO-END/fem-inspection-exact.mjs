import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const url = process.argv[2] ?? APPS["2d"].url;
const app = { ...APPS["2d"], url };
const browser = await chromium.launch();
const output = fileURLToPath(new URL(`./🗑️generated/fem-inspection-exact-2d-${new URL(url).port}`, import.meta.url));
const ctx = new Ctx(app, browser, { out: output, shots: output });
try {
  await ctx.init();
  await ctx.boot(180000);
  const slider = label => ctx.inspTree().getByRole("slider", { name: label, exact: true });
  const readSlider = async label => Number(await slider(label).getAttribute("aria-valuenow"));
  const observed = (label, expected) => ctx.until(async () => Math.abs(await readSlider(label) - expected) < 1e-8, 20000, 300);
  const nudge = async (label, direction, expected) => {
    await slider(label).press(direction);
    assert.ok(await observed(label, expected) >= 0, `${label} should be ${expected}; read ${await readSlider(label)}`);
  };
  const changedMaterial = await ctx.editField(app.rows.material, "Young's Modulus", {
    keys: ["material.e"], value: 200000000000, group: "Materials",
  });
  assert.ok(changedMaterial.pass, changedMaterial.observed);
  console.log(changedMaterial.observed);
  const material = await ctx.selection();
  assert.ok(material.id, "selected material has an ID");
  assert.equal(await readSlider("Poisson Ratio"), 0.3);
  for (const value of [0.29, 0.28, 0.27, 0.26, 0.25]) await nudge("Poisson Ratio", "ArrowLeft", value);
  const density = await ctx.editField(app.rows.material, "Density", { keys: ["material.rho"], value: 7800, stay: true });
  assert.ok(density.pass, density.observed);
  console.log(density.observed);
  assert.equal((await ctx.selection()).id, material.id, "consecutive edits preserve the material selection");

  const selectRegion = async () => assert.ok((await ctx.selectRow(app.rows.region, { group: "Regions" })).ok, "region selected");
  await selectRegion();
  assert.equal(await readSlider("Thickness"), 0.2, "Demo thickness");
  for (const value of [0.21, 0.22]) await nudge("Thickness", "ArrowRight", value);
  assert.ok((await ctx.selectRow(app.rows.material, { group: "Materials" })).ok, "other entity selected");
  assert.equal((await ctx.selection()).id, material.id, "same material reselected");
  assert.ok(await observed("Poisson Ratio", 0.25) >= 0, "material preserves the exact ratio after reselection");
  await selectRegion();
  assert.ok(await observed("Thickness", 0.22) >= 0, "region preserves the exact thickness after reselection");
  assert.ok(await ctx.solved(150000) >= 0, "a current converged result returns");
  assert.equal(ctx.consoleSince(0).fatal, 0, "no fatal browser errors");
  console.log(JSON.stringify({ poissonRatio: 0.25, thickness: await readSlider("Thickness"), caption: await ctx.caption() }));
} finally {
  await browser.close();
}
