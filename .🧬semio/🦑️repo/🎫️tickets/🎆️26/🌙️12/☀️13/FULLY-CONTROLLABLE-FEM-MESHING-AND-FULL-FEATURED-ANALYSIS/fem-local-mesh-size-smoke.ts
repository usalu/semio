import { mkdirSync, writeFileSync } from "node:fs";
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
const out = join(import.meta.dir, "🗑️generated", "local-mesh-size-" + dimension + "-" + url.port);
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

const is2d = dimension === "2d";
const target = is2d ? "n2" : "n20_l1";
const at = is2d ? [11, 2.8] : [11, 1, 0.2];
const labels = ["X", "Y", "Z"];
const meshValue = 0.6;
const radius = 0.4;
let sectionId = "";
async function openMesh() {
  await ctx.panel("Settings", true);
  const tab = ctx.page.getByRole("tab", { name: "Mesh", exact: true });
  await tab.waitFor({ state: "visible" });
  if (await tab.getAttribute("aria-selected") !== "true") await tab.click();
}
const remove = () => ctx.page.getByRole("button", { name: "Remove", exact: true });
const section = () => ctx.page.locator('[id="' + sectionId + '"]');
async function enter(scope, name: string, value: string) {
  const select = scope.getByRole("combobox", { name, exact: true });
  if (await select.count()) {
    if (!(await ctx.chooseOption(select, value)).ok) throw Error(name + " could not select " + value);
    return;
  }
  const input = scope.getByRole("textbox", { name, exact: true });
  await input.fill(value);
  await input.press("Tab");
}
async function setNumber(name: string, value: number) {
  const input = section().getByRole("spinbutton", { name, exact: true });
  await input.fill(String(value));
  await input.press("Enter");
}
async function number(name: string) {
  const input = section().getByRole("spinbutton", { name, exact: true });
  return Number(await input.inputValue({ timeout: 1000 }));
}
async function requireTarget(expected: string) {
  let actual = "";
  if (await ctx.until(async () => {
    const pick = section().getByRole("combobox", { name: "Target ID", exact: true });
    const text = section().getByRole("textbox", { name: "Target ID", exact: true });
    actual = await pick.count() ? (await pick.textContent())?.trim() ?? "" : await text.inputValue({ timeout: 1000 });
    return actual === expected;
  }, 15_000, 120) < 0) throw Error("Expected target " + expected + ", read " + actual);
}
async function checkPoint(point: number[], size: number, reach: number) {
  const expected = [...point, size, reach];
  const fields = [...labels.slice(0, point.length), "Mesh Size", "Radius"];
  if (await ctx.until(async () => {
    const actual = await Promise.all(fields.map(number));
    return actual.every((value, i) => value === expected[i]);
  }, 20_000, 120) < 0) throw Error("The authored point, size or radius did not persist");
}
async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await openMesh();
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  await openMesh();
  const before = await remove().count();
  await enter(ctx.page, "Add Node Size", target);
  if (await ctx.until(async () => await remove().count() === before + 1, 20_000, 120) < 0) throw Error("The named node size was not created");
  const button = remove().last();
  const id = await button.getAttribute("id");
  if (!id?.endsWith(".remove")) throw Error("The created size has no recognizable identity: " + id);
  sectionId = id.slice(0, -".remove".length);
  await requireTarget(target);
  steps.push("created a size on exact node " + target);
  await setNumber("Mesh Size", meshValue);
  if (await ctx.until(async () => await number("Mesh Size") === meshValue, 15_000, 120) < 0) throw Error("The node size edit never committed");
  await setNumber("Radius", radius);
  if (await ctx.until(async () => await number("Radius") === radius, 15_000, 120) < 0) throw Error("The radius edit never committed");
  const member = is2d ? "e3" : "e1";
  await enter(section(), "Move mesh size to · Element", member);
  await requireTarget(member);
  await enter(section(), "Move mesh size to · " + (is2d ? "Region" : "Solid"), "First Floor Slab");
  await requireTarget("First Floor Slab");
  await enter(section(), "Move mesh size to · Point", "[11]");
  const refusal = await ctx.waitAlert(/needs finite|exact mesh size target|edit could not be applied/i, 10_000);
  if (!refusal) throw Error("The incomplete point did not produce an accessible refusal");
  await requireTarget("First Floor Slab");
  const draft = section().getByRole("textbox", { name: "Move mesh size to · Point", exact: true });
  await draft.press("Escape");
  steps.push("retargeted through the exact member and slab and discarded the refused incomplete point");
  await enter(section(), "Move mesh size to · Point", JSON.stringify(at));
  await checkPoint(at, meshValue, radius);
  const moved = [at[0] + 0.125, ...at.slice(1)];
  await setNumber("X", moved[0]);
  await checkPoint(moved, meshValue, radius);
  if (process.env.FEM_CROWDED_MESH === "1") {
    const reportPrefix = "/fem" + dimension + "-play-mesh.report.";
    const metric = ctx.page.locator('[id*="' + reportPrefix + '"][id$=".elements"]');
    const index = ctx.page.locator('[id$="' + reportPrefix + 'index"]');
    const report = metric.or(index);
    async function readQuality() {
      if (!(await metric.count())) {
        await index.scrollIntoViewIfNeeded();
        const branch = ctx.page.locator('[role="treeitem"][aria-expanded][id*="' + reportPrefix + '"]').first();
        await branch.waitFor({ state: "visible", timeout: 15_000 });
        if (await branch.getAttribute("aria-expanded") === "false") await branch.click();
      }
      await metric.first().waitFor({ state: "visible", timeout: 15_000 });
    }
    await ctx.panel("Settings", false);
    if (await ctx.solved(45_000) < 0) throw Error("The recomputed mesh did not settle: " + await ctx.caption());
    await openMesh();
    if (await ctx.until(async () => await report.count() > 0, 20_000, 120) < 0) {
      const shown = await ctx.page.locator('[id*="-play-mesh.report."]').evaluateAll(nodes => nodes.map(node => node.id));
      throw Error("The solved mesh report was absent: " + JSON.stringify(shown));
    }
    await readQuality();
    await enter(ctx.page, "Add Point Size", JSON.stringify(at));
    if (await ctx.until(async () => await remove().count() === before + 2, 20_000, 120) < 0) throw Error("The mesh report displaced the second override's controls");
    const id = await remove().last().getAttribute("id");
    if (!id?.endsWith(".remove") || id === sectionId + ".remove") throw Error("The second size must have its own stable identity");
    const second = ctx.page.locator('[id="' + id.slice(0, -".remove".length) + '"]');
    const input = second.getByRole("spinbutton", { name: "X", exact: true });
    const next = at[0] + 0.25;
    await input.fill(String(next));
    await input.press("Enter");
    await ctx.panel("Settings", false);
    if (await ctx.solved(45_000) < 0) throw Error("The second override did not re-solve: " + await ctx.caption());
    await openMesh();
    if (await ctx.until(async () => Number(await input.inputValue({ timeout: 1000 })) === next && await report.count() > 0, 20_000, 120) < 0) {
      throw Error("The second override or mesh report was lost on reopening Settings");
    }
    await readQuality();
    await checkPoint(moved, meshValue, radius);
    await second.getByRole("button", { name: "Remove", exact: true }).click();
    if (await ctx.until(async () => await second.count() === 0, 20_000, 120) < 0) throw Error("The second size was not removed");
    steps.push("kept two distinct editable point overrides and settled mesh quality in the same panel");
  }
  await ctx.panel("Settings", false);
  await openMesh();
  await checkPoint(moved, meshValue, radius);
  steps.push("retargeted the same size, changed X, and reopened the stored point and radius");
  await section().getByRole("button", { name: "Remove", exact: true }).click();
  if (await ctx.until(async () => await section().count() === 0, 20_000, 120) < 0) throw Error("The local size was not removed");
  await history("Undo");
  await checkPoint(moved, meshValue, radius);
  await history("Redo");
  if (await ctx.until(async () => await section().count() === 0, 20_000, 120) < 0) throw Error("Redo did not remove the same size");
  steps.push("deleted, restored by Undo, and removed again by Redo");
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, steps, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("local-mesh-size-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
