import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { visibleSolidEdge, visibleSolidVertex } from "./fem3d-viewport-face-hit.ts";

const [dimension, address] = process.argv.slice(2);
if (dimension !== "3d" || !address) throw Error("Pass 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const { writeGuestTrace } = await import(join(matrix, "guest-trace.mjs"));
const out = join(import.meta.dir, "🗑️generated", "solid-authoring-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];
const diagnostics: Record<string, unknown> = {};
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receiptUrl);
  const data = await response.json() as { wasmSha256?: string };
  if (!response.ok || !data.wasmSha256 || !/^[0-9a-f]{64}$/.test(data.wasmSha256)) throw Error("Missing component receipt");
  return data.wasmSha256;
}
const wasmSha256 = await digest();


if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("The origin is serving an unexpected component");
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "fem3d-solid-authoring.json"), "utf8"));
const specs = [
  ["axis", "Axis", "solid.axis"],
  ["base", "Base", "solid.base"],
  ["height", "Height", "solid.height"],
  ["layers", "Layers", "solid.layers"],
  ["meshSize", "Mesh Size", "solid.mesh-size"],
] as const;
type ValueKey = typeof specs[number][0];
const row = /Exact extrusion fixture/;

async function selectSolid(expectedId?: string) {
  await ctx.panel("Artifact", true);
  await ctx.expandGroup("Solids");
  const solids = ctx.artTree().locator('[data-tree-window-key*="solids"]').last();
  if (await solids.count()) {
    await solids.evaluate(window => window.lastElementChild?.scrollIntoView({ block: "end" }));
    await ctx.treeSettled();
  }
  const picked = await ctx.selectRow(row, { group: "Solids" });
  if (!picked.ok) throw Error(picked.why ?? "Could not select the authored solid");
  const id = picked.sel?.id ?? (await ctx.selection()).id;
  if (!id || expectedId && id !== expectedId) throw Error("The inspector has a different solid identity");
  return id;
}

async function field(label: string, key: string) {
  const result = await ctx.field(label, [key]);
  if (!result) throw Error("Missing " + label + " control");
  return result;
}

async function inspect(expected: Record<ValueKey, number | string>, material: string) {
  const actual: Partial<Record<ValueKey, number | string>> = {};
  for (const [key, label, id] of specs) {
    const value = await ctx.readField(await field(label, id));
    actual[key] = key === "axis" ? value : Number(value);
  }
  diagnostics.lastProperties = actual;
  for (const [key] of specs) if (actual[key] !== expected[key]) throw Error(key + " stored " + actual[key] + " instead of " + expected[key]);
  for (const [name, key] of [["Outline", "outline"], ["Holes", "holes"]]) {
    const raw = await ctx.readField(await field(name, "solid." + key));
    if (JSON.stringify(JSON.parse(raw)) !== JSON.stringify(fixture[key])) throw Error(name + " changed to " + raw);
  }
  const assigned = await ctx.readField(await field("Material", "solid.material"));
  if (assigned !== material) throw Error("Unexpected material " + assigned);
}

async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.panel("Artifact", true);
}
const absent = async () => await ctx.rowLoc(row).count() === 0;
const surface = () => ctx.page.locator('.semio-world-3d-host[data-surface-id*="fem3d.play.model"]').first();

async function clickComponent(expected: { x: number; y: number; target: string }) {
  await ctx.page.mouse.click(expected.x, expected.y);
  if (await ctx.until(async () => {
    const state = JSON.parse((await surface().getAttribute("data-guest-selection-json")) ?? "{}");
    return state.selectedIds?.includes(expected.target);
  }, 15_000, 100) < 0) throw Error("The guest did not select " + expected.target);
}

async function requireOutline(expected: number[][], reason: string) {
  if (await ctx.until(async () => JSON.stringify(JSON.parse(await ctx.readField(await field("Outline", "solid.outline")))) === JSON.stringify(expected), 20_000, 120) < 0) {
    throw Error(reason);
  }
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  const materialRow = APPS["3d"].rows.material;
  const picked = await ctx.selectRow(materialRow, { group: "Materials" });
  const materialId = picked.sel?.id ?? (await ctx.selection()).id;
  if (!picked.ok || !materialId) throw Error("The fixture material could not be selected");
  const material = await ctx.readField(await field("Name", "material.name"));
  const values = fixture.initial;
  const created = await ctx.runAction("addSolid", {
    name: fixture.name, outline: JSON.stringify(fixture.outline), holes: JSON.stringify(fixture.holes),
    axis: values.axis, baseZ: values.base, height: values.height, layers: values.layers,
    meshSize: values.meshSize, materialId,
  }, { win: "model", timeout: 36_000, verify: { post: async () => !(await absent()) } });
  diagnostics.submission = created.observed;
  if (!created.pass) throw Error(created.observed + " · " + (await ctx.alerts()).join(" · "));
  const id = await selectSolid();
  await inspect(values, material);
  steps.push("created an arbitrary extruded outline with its hole and exact extrusion properties");

  const expected = { ...values };
  for (const [key, label, token] of specs) {
    const input = await field(label, token);
    await ctx.setField(input, fixture.edits[key]);
    expected[key] = fixture.edits[key];
    const isCurrent = async () => {
      const current = await ctx.readField(await field(label, token));
      return (key === "axis" ? current : Number(current)) === expected[key];
    };
    if (await ctx.until(isCurrent, 20_000, 120) < 0) throw Error(label + " was not updated");
    const reselected = await ctx.selectRow(materialRow, { group: "Materials" });
    if (!reselected.ok) throw Error("Could not switch away from the edited solid");
    await selectSolid(id);
    await inspect(expected, material);
  }
  steps.push("modified axis, base, height, layers and mesh size without altering outline or hole");

  await ctx.inspTree().getByRole("treeitem", { name: "Focus", exact: true }).click();
  if (await ctx.util(/^Select Edges\b/) < 0) throw Error("Select Edges could not be activated");
  await surface().locator("canvas").waitFor({ state: "visible" });
  const outline = fixture.outline as number[][];
  const outlineOrdinals = new Set(outline.map((_, index) => index));
  let edge: Awaited<ReturnType<typeof visibleSolidEdge>> | undefined;
  await ctx.until(async () => {
    edge = await visibleSolidEdge(surface(), id, outlineOrdinals).catch(() => undefined);
    return edge !== undefined;
  }, 20_000, 150);
  if (!edge) throw Error("The authored outline has no visible edge to pick");
  const pickedEdge = edge;
  await clickComponent(pickedEdge);
  await ctx.inspTree().getByRole("treeitem", { name: "Insert Vertex", exact: true }).click();
  const start = outline[pickedEdge.ordinal];
  const end = outline[(pickedEdge.ordinal + 1) % outline.length];
  const splitOutline = outline.toSpliced(pickedEdge.ordinal + 1, 0, start.map((coordinate, index) => (coordinate + end[index]) * 0.5));
  await selectSolid(id);
  await requireOutline(splitOutline, "The solid outline did not split at the picked edge midpoint");
  await history("Undo");
  await selectSolid(id);
  await inspect(expected, material);
  steps.push("picked the exact authored outline edge in Model, split it through Inspection and restored it with Undo");

  if (await ctx.util(/^Select Vertices\b/) < 0) throw Error("Select Vertices could not be activated");
  let vertex: Awaited<ReturnType<typeof visibleSolidVertex>> | undefined;
  await ctx.until(async () => {
    vertex = await visibleSolidVertex(surface(), id, outline.length * 2).catch(() => undefined);
    return vertex !== undefined;
  }, 20_000, 150);
  if (!vertex) throw Error("The authored outline has no visible corner to pick");
  await clickComponent(vertex);
  const index = Math.floor(vertex.ordinal / 2);
  const coordinate = await field("Points " + (index + 1) + " · X", "vertex.point." + index + ".0");
  const moved = outline.map(([x, y], position) => [position === index ? x + 0.125 : x, y]);
  await ctx.setField(coordinate, moved[index][0]);
  await selectSolid(id);
  await requireOutline(moved, "Editing the picked corner did not move exactly one authored point");
  await history("Undo");
  await selectSolid(id);
  await inspect(expected, material);
  steps.push("picked the exact authored corner in Model, moved its footprint coordinate and restored it with Undo");

  await ctx.inspTree().getByRole("button", { name: "Delete", exact: true }).last().click();
  if (await ctx.until(absent, 20_000, 120) < 0) throw Error("Delete did not remove the solid");
  await history("Undo");
  await selectSolid(id);
  await inspect(expected, material);
  await history("Redo");
  if (await ctx.until(absent, 20_000, 120) < 0) throw Error("Redo did not remove the solid again");
  steps.push("Delete, same-identity Undo and Redo preserved the authored shape");
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps, diagnostics }, null, 2));
  console.log("PASS 3d " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, steps, diagnostics, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  if (process.env.FEM_GUEST_TRACE === "1") await writeGuestTrace(ctx.page, join(out, "guest-trace.json")).catch(() => undefined);
  await ctx.shot("solid-authoring-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
