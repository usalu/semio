import assert from "node:assert/strict";

export function parseCurve(text) {
  const points = text.split(";").map((row) => row.split(",").map((value) => value.trim() ? Number(value.trim()) : NaN));
  assert.ok(points.length >= 2 && points.every((point) => point.length === 2 && point.every(Number.isFinite)), "Curve field must contain finite x,y pairs");
  return points;
}

export async function inspectCurveReady(page, { startupTimeout = 90000, startNest }) {
  await page.getByRole("tab", { name: "Layout", exact: true }).first().click();
  const run = await startNest(page);
  const completed = await page.waitForFunction(({ run }) => {
    const status = document.querySelector(`[data-ui-node-key="${run}.status"]`)?.textContent?.trim() ?? "";
    const progress = document.querySelector(`[data-ui-node-key="${run}.progress"]`);
    const value = progress?.getAttribute("aria-valuetext") ?? progress?.getAttribute("aria-label") ?? "";
    if (!/\bCurve ready\b/.test(status) && !/\bCurve ready\b/.test(value)) return null;
    return { status, value };
  }, { run }, { timeout: startupTimeout });
  const result = await completed.jsonValue();
  assert.doesNotMatch(`${result.status} ${result.value}`, /\bCompressing\b/);
  return { run, ...result };
}

export async function inspectCurve(page, { startupTimeout = 90000, awaitReady } = {}) {
  const expected = [[0, 0], [600, 0], [600, 400], [1000, 400]];
  const copies = ["linear:copy:long-rail#0", "linear:copy:long-rail#1", "linear:copy:short-rail#0", "linear:copy:short-rail#1", "linear:copy:short-rail#2"];
  const layout = page.getByRole("tab", { name: "Layout", exact: true }).first();
  await layout.click();
  const tree = page.getByRole("button", { name: "Artifact", exact: true });
  const target = page.locator("[data-ui-node-key=\"linear:target\"]:visible").first();
  const openTree = async () => { if (!await target.isVisible()) await tree.click(); await target.waitFor({ state: "visible" }); };
  const readCopies = async () => {
    await openTree();
    const keys = await page.locator("[data-ui-node-key^=\"linear:copy:\"]:visible").evaluateAll((nodes) => [...new Set(nodes.map((node) => node.getAttribute("data-ui-node-key")).filter((key) => /^linear:copy:[^#]+#\d+$/.test(key ?? "")))].sort());
    assert.deepEqual(keys, copies, "Curve source copies and quantities must match the example");
    return keys;
  };
  await openTree();
  const initialCopies = await readCopies();
  await awaitReady?.();
  await target.locator("[data-slot=\"tree-label\"]").first().click();
  const field = page.getByRole("textbox", { name: "Target points: x,y; x,y", exact: true });
  if (!await field.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await field.waitFor({ state: "visible", timeout: startupTimeout });
  const help = page.locator("[data-ui-node-key=\"nest-nest2d-inspector.linear-target-edit\"]:visible").first();
  await help.waitFor({ state: "visible" });
  assert.match(await help.innerText(), /Drag the cross to move the curve.*point handle.*arrow keys/i);
  const initial = parseCurve(await field.inputValue());
  assert.deepEqual(initial, expected, "The loaded example must expose its exact authored points");
  const waitPoints = async (points) => page.waitForFunction(({ points }) => {
    const input = document.querySelector("[data-ui-node-key=\"nest-nest2d-inspector.linearCurve.control\"]");
    if (!(input instanceof HTMLInputElement)) return false;
    const actual = input.value.split(";").map((row) => row.split(",").map(Number));
    return actual.length === points.length && actual.every((point, index) => point.length === 2 && point.every((value, axis) => value === points[index][axis]));
  }, { points }, { timeout: startupTimeout });
  const drawing = page.getByRole("group", { name: "Nesting layout", exact: true })
    .and(page.locator("[data-drawing-surface]")).first();
  await drawing.waitFor({ state: "visible", timeout: startupTimeout });
  await drawing.focus();
  await page.keyboard.press("ArrowRight");
  const moved = initial.map(([x, y]) => [x + 1, y]);
  await waitPoints(moved);
  assert.deepEqual(parseCurve(await field.inputValue()), moved, "Every target point must move by the same 1 mm");
  await drawing.focus();
  await page.keyboard.press("ArrowLeft");
  await waitPoints(initial);
  const restored = parseCurve(await field.inputValue());
  assert.deepEqual(restored, initial, "The inverse nudge must restore all coordinates");
  const finalCopies = await readCopies();
  assert.deepEqual(finalCopies, initialCopies, "Nudging must preserve source quantities");
  await page.locator("canvas:visible").first().waitFor({ state: "visible" });
  return { initial, moved, restored, copies: finalCopies };
}
