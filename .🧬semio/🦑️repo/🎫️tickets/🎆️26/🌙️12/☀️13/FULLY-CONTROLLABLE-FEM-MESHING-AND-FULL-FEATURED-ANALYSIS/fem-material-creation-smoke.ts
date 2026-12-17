import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const out = join(import.meta.dir, "🗑️generated", "material-creation-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receiptUrl);
  const data = await response.json() as { wasmSha256?: string };
  if (!response.ok || !data.wasmSha256 || !/^[0-9a-f]{64}$/.test(data.wasmSha256)) throw Error("Missing component receipt");
  return data.wasmSha256;
}
const wasmSha256 = await digest();
if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("Unexpected serving component");
const fixture = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/🏗️fem/⚙️engine/🧱️material/🧪️tests/🧫️fixtures/material-creation.json"), "utf8"));
const input = fixture[dimension].input;
const poisson = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/🏗️fem/🧪️tests/🧱️material-receiving/poisson-ratio-edits.json"), "utf8"));
const row = /^Portable concrete(?: |$)/;
const names = { e: "Young's Modulus", g: "Shear Modulus", nu: "Poisson Ratio", rho: "Density", alpha: "Thermal Expansion" };
const fields = Object.keys(names).filter(key => key in input);
async function select(expectedId?: string) {
  const result = await ctx.selectRow(row, { group: "Materials" });
  if (!result.ok) throw Error(result.why ?? "Could not select the authored material");
  const id = (await ctx.selection()).id;
  if (!id || expectedId && id !== expectedId) throw Error("Material identity changed");
  return id;
}
async function inspect(expected) {
  const actual = {};
  for (const key of fields) {
    const field = await ctx.field(names[key], ["material." + key]);
    if (!field) throw Error(names[key] + " is missing");
    const raw = await ctx.readField(field);
    if (!raw) throw Error(names[key] + " has no stored value");
    actual[key] = Number(raw);
  }
  if (!fields.every(key => actual[key] === expected[key])) throw Error("Stored material properties " + JSON.stringify(actual) + " differ from the authored values " + JSON.stringify(expected));
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  ctx.verbKinds = new Map([["addMaterial", "command"]]);
  const added = await ctx.runAction("addMaterial", input, { win: "model", timeout: 36_000 });
  if (!added.pass || !added.observed.includes("via command")) throw Error(added.observed);
  const materialId = await select();
  await inspect(input);
  steps.push("created one material with all fixture properties persisted");
  const thermal = await ctx.field(names.alpha, ["material.alpha"]);
  const updated = { ...input, alpha: input.alpha * 2 };
  await ctx.setField(thermal, updated.alpha);
  if (await ctx.until(async () => Number(await ctx.readField(await ctx.field(names.alpha, ["material.alpha"]))) === updated.alpha, 15_000, 120) < 0) throw Error("The authored thermal expansion edit did not commit");
  await ctx.toSummary();
  await select(materialId);
  await inspect(updated);
  steps.push("edited thermal expansion while retaining the other properties");
  const propertyEdits = { e: input.e + 1_250_000_000, rho: input.rho + 0.125, ...(input.g === undefined ? {} : { g: input.g + 125_000_000 }) };
  for (const [key, value] of Object.entries(propertyEdits)) {
    const field = await ctx.field(names[key], ["material." + key]);
    if (!field) throw Error("Missing editable " + names[key]);
    await ctx.setField(field, value);
    updated[key] = value;
    await ctx.toSummary();
    await select(materialId);
    await inspect(updated);
    steps.push("persisted " + names[key] + " while retaining the other properties");
  }
  const materialName = "Portable concrete verified";
  const name = await ctx.field("Name", ["material.name"]);
  if (!name) throw Error("Missing editable material name");
  await ctx.setField(name, materialName);
  await ctx.toSummary();
  await select(materialId);
  if (await ctx.readField(await ctx.field("Name", ["material.name"])) !== materialName) throw Error("Material name did not persist");
  await inspect(updated);
  steps.push("persisted the material name under the same identity");
  for (const test of poisson.cases.filter(test => Number.isFinite(Number(test.value)))) {
    const field = await ctx.field(names.nu, ["material.nu"]);
    if (!field) throw Error("Missing editable Poisson ratio");
    await ctx.setField(field, test.value);
    if (test.accepted) updated.nu = Number(test.value);
    await ctx.toSummary();
    await select(materialId);
    await inspect(updated);
    steps.push((test.accepted ? "persisted exact Poisson ratio " : "preserved Poisson ratio after out-of-range input ") + test.value);
  }
  await ctx.inspTree().getByRole("button", { name: "Delete", exact: true }).last().click();
  if (await ctx.until(async () => await ctx.rowLoc(row).count() === 0, 20_000, 120) < 0) throw Error("The unused material was not removed");
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: "Undo", exact: true }).first().click();
  await select(materialId);
  await inspect(updated);
  if (await ctx.readField(await ctx.field("Name", ["material.name"])) !== materialName) throw Error("Undo did not restore the material name");
  steps.push("removed and restored the exact material with Undo");
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, steps, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("material-creation-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
