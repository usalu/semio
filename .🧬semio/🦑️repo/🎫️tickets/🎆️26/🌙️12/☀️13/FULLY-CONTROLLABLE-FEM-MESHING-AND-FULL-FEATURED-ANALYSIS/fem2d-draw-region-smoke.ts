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
const { writeGuestTrace } = await import(join(matrix, "guest-trace.mjs"));

if (dimension !== "2d") throw Error("Draw Region uses the FEM 2D Model canvas");
const fixtureRoot = join(root, "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/🖱️canvas-gesture/🧪️tests/🔬️unit");
const read = file => JSON.parse(readFileSync(join(fixtureRoot, file), "utf8"));
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receiptUrl);
  const identity = await response.json();
  if (!response.ok || !/^[0-9a-f]{64}$/.test(identity.wasmSha256)) throw Error("Missing component receipt");
  return identity.wasmSha256;
}
const wasmSha256 = await digest();
if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("The origin is serving an unexpected component");
const firstUse = process.env.FEM_FIRST_REGION_DRAW === "1";
const out = join(import.meta.dir, "🗑️generated", "canvas-draw-region-2d-" + url.port + (firstUse ? "-first-use" : ""));
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS["2d"], url: url.href }, browser, { out, shots: join(out, "shots") });
const fixture: { points: [number, number][]; minimum: number } = read("🔣️region-polygon.json");
const projection = read("🔣️boundary-drag.json");
const origin = [-5, 7] as const;
const outline = fixture.points.map(([x, y]) => [x + origin[0], y + origin[1]] as const);
if (outline.length !== fixture.minimum) throw Error("The test should draw exactly the minimum valid outline");

const name = "Canvas polygon fixture";
const thickness = 0.02345;
const row = /Canvas polygon fixture/;
const steps: string[] = [];
const evidence: unknown[] = [];
const dialog = () => ctx.page.getByRole("dialog").filter({ hasText: "Add Region from Drawn Outline" });
const canvas = () => ctx.modelPanel().locator("canvas").first();
const regionRow = () => ctx.page.getByRole("treeitem").filter({ hasText: name });

async function point([x, y]: readonly [number, number]) {
  const box = await canvas().boundingBox();
  if (!box) throw Error("Model canvas is unavailable");
  const px = box.x + box.width / 2 + (40 + x * projection.scale) * projection.zoom;
  const py = box.y + box.height / 2 + (40 - y * projection.scale) * projection.zoom;
  if (px < box.x || px >= box.x + box.width || py < box.y || py >= box.y + box.height) throw Error("Fixture vertex is out of the viewport");
  return [px, py] as const;
}
async function inspect(materialName: string, expectedId?: string) {
  const result = await ctx.selectRow(row, { group: "Regions" });
  if (!result.ok) throw Error(result.why ?? "Could not select the authored region");
  const id = result.sel?.id ?? (await ctx.selection()).id;
  if (!id || expectedId && id !== expectedId) throw Error("Expected region " + expectedId + ", selected " + id);
  const fields = [
    ["Outline", "region.outline"], ["Thickness", "region.thickness"], ["Material", "region.material"],
  ] as const;
  const readFields = async () => {
    const [footprint, plate, material] = await Promise.all(fields.map(([label, key]) => ctx.field(label, [key])));
    if (!footprint || !plate || !material) return false;
    const points = JSON.parse(await ctx.readField(footprint));
    return Number(await ctx.readField(plate)) === thickness && await ctx.readField(material) === materialName && points.length === outline.length &&
      points.every((p, index) => p.length === 2 && p.every((v, axis) => Math.abs(v - outline[index][axis]) < 0.051));
  };
  if (await ctx.until(readFields, 20_000, 120) < 0) throw Error("The drawn footprint or exact thickness did not persist");
  return id;
}
async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.panel("Artifact", true);
  await ctx.panel("Inspection", true);
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  const material = await ctx.selectRow(APPS["2d"].rows.material, { group: "Materials" });
  const materialId = material.sel?.id ?? (await ctx.selection()).id;
  if (!material.ok || !materialId) throw Error("Could not read the available material ID");
  const materialName = await ctx.field("Name", ["material.name"]);
  if (!materialName) throw Error("Could not read the selected material name");
  const expectedMaterial = await ctx.readField(materialName);
  if (await ctx.util(/^Draw Region:/) < 0) throw Error("Draw Region could not be activated");
  await ctx.canvasLayout();
  const pixels = await Promise.all(outline.map(point));
  const visible = await canvas().evaluate((element, points) => points.every(([x, y]) => document.elementFromPoint(x, y) === element), pixels);
  if (!visible) throw Error("Another control covers a drawing point");
  const minX = Math.floor(Math.min(...pixels.map(([x]) => x)) - 12);
  const minY = Math.floor(Math.min(...pixels.map(([, y]) => y)) - 12);
  const width = Math.ceil(Math.max(...pixels.map(([x]) => x)) - minX + 12);
  const height = Math.ceil(Math.max(...pixels.map(([, y]) => y)) - minY + 12);
  const clip = { x: minX, y: minY, width, height };
  const clean = await ctx.hash(clip);
  if (!firstUse) {
    await ctx.page.mouse.click(...pixels[0]);
    await ctx.page.mouse.click(...pixels[1]);
    if (await ctx.until(async () => await ctx.hash(clip) !== clean, 8000, 120) < 0) throw Error("Drawing did not show a preview");
    await ctx.page.keyboard.press("Escape");
    if (await ctx.until(async () => await ctx.hash(clip) === clean, 8000, 120) < 0) throw Error("Escape did not clear the preview");
    if (await dialog().count() || await regionRow().count()) throw Error("Cancelling the drawing opened a form or authored a region");
    steps.push("drew a preview and cancelled without creating a region");
  }

  for (const at of [...pixels, pixels[0]]) {
    const hit = await canvas().evaluate((element, [x, y]) => document.elementFromPoint(x, y) === element, at);
    const tool = await ctx.btn(/^Draw Region:/).first().getAttribute("aria-pressed");
    if (!hit) throw Error("The armed canvas is covered after cancellation");
    evidence.push({ at, hit, tool, before: await ctx.hash(clip) });
    await ctx.page.mouse.click(...at);
  }
  await dialog().waitFor({ state: "visible", timeout: 15_000 });
  await dialog().getByRole("textbox", { name: "Name", exact: true }).fill(name);
  await dialog().getByRole("textbox", { name: "Existing Material ID", exact: true }).fill(materialId);
  await dialog().getByRole("spinbutton", { name: "Thickness (m)", exact: true }).fill(String(thickness));
  await dialog().getByRole("button", { name: "Add Region", exact: true }).click();
  await dialog().waitFor({ state: "hidden", timeout: 15_000 });
  if (await ctx.util("Direct Select") < 0) throw Error("Could not leave the polygon utility");
  const id = await inspect(expectedMaterial);
  steps.push("created the drawn triangle with the selected material and exact thickness");

  await history("Undo");
  if (await ctx.until(async () => await regionRow().count() === 0, 20_000, 120) < 0) throw Error("Undo did not remove the drawn region");
  await history("Redo");
  await inspect(expectedMaterial, id);
  steps.push("Undo removed the region and Redo restored the same id and footprint");
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps, id }, null, 2));
  console.log("PASS " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, steps, evidence, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  if (process.env.FEM_GUEST_TRACE === "1") await writeGuestTrace(ctx.page, join(out, "guest-trace.json")).catch(() => undefined);
  await ctx.shot("canvas-draw-region-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
