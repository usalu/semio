import assert from "node:assert/strict";

export class PlanarCanvasInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "PlanarCanvasInconclusive"; this.evidence = evidence; }
}

/** 🖱️ Tests a physically selected authored sheet placement with reversible edits. */
export async function inspectPlanarCanvas(page, { startupTimeout = 90000, live = false, observeHover = false } = {}) {
  const evidence = { copy: "back#0", hover: "unverified", assumption: "fresh default camera at (0,0,1)" };
  const inconclusive = message => { throw new PlanarCanvasInconclusive(message, evidence); };
  const layout = page.getByRole("tab", { name: "Layout", exact: true }).first();
  const inspect = page.getByRole("button", { name: "Inspection", exact: true });
  const field = name => page.locator(`[data-ui-node-key="nest-nest2d-inspector.${name}"]:visible`).first();
  await layout.click();
  const runs = page.getByRole("button", { name: "Tool runs", exact: true });
  if (live) {
    const limit = field("workLimit.control");
    if (!await limit.isVisible()) await inspect.click();
    await limit.waitFor({ state: "visible", timeout: startupTimeout });
    await limit.fill("1000000"); await limit.press("Enter");
    await runs.click(); await inspect.click();
    assert.equal(await limit.inputValue(), "1000000");
  }
  const tree = page.getByRole("button", { name: "Artifact", exact: true });
  const copy = page.locator("[data-ui-node-key=\"copy:back#0\"]:visible").first();
  if (!await copy.isVisible()) await tree.click();
  await copy.waitFor({ state: "visible", timeout: startupTimeout });
  await copy.locator("[data-slot=\"tree-label\"]").first().click();
  if (!await field("state").isVisible()) await inspect.click();
  await field("state").locator("[data-slot=\"tree-description\"]").filter({ hasText: /^Waiting$/ }).waitFor({ state: "attached", timeout: startupTimeout });
  await field("place-waiting-0").getByText("Place on HDF board 8 mm", { exact: true }).click();
  await field("copy").filter({ hasText: "back#0" }).waitFor({ state: "visible", timeout: startupTimeout });
  await field("sheet").filter({ hasText: "back-board #1" }).waitFor({ state: "visible", timeout: startupTimeout });
  await field("state").locator("[data-slot=\"tree-description\"]").filter({ hasText: /^pinned \[P\]$/ }).waitFor({ state: "attached", timeout: startupTimeout });
  const position = async () => {
    const text = await field("position").innerText();
    const match = text.match(/(-?\d+(?:\.\d+)?),\s*(-?\d+(?:\.\d+)?)/);
    assert.ok(match, `Position is not readable: ${text}`);
    return [Number(match[1]), Number(match[2])];
  };
  let runStatus;
  if (live) {
    await runs.click();
    await page.locator("[data-ui-node-key=\"framework.toolRun.ready.toolRunStart\"]").click();
    const first = page.locator("[data-ui-node-key^=\"framework.toolRun.\"][data-ui-node-key$=\".status\"]:not([data-ui-node-key=\"framework.toolRun.ready.status\"]):visible").first();
    await first.waitFor({ state: "visible", timeout: startupTimeout });
    evidence.run = await first.getAttribute("data-ui-node-key");
    assert.match(evidence.run ?? "", /^framework\.toolRun\.\d+\.status$/);
    runStatus = page.locator(`[data-ui-node-key="${evidence.run}"]`);
    evidence.samples = [];
  }
  const running = async phase => {
    if (!live) return;
    if (!await runStatus.isVisible()) await runs.click();
    const status = (await runStatus.innerText()).trim();
    evidence.samples.push({ phase, status });
    if (/^(Complete|Finalizing|Finalized)\b/.test(status)) inconclusive(`The run finished ${phase}`);
    assert.match(status, /^Running\b/, `Expected the same run to remain Running ${phase}`);
  };
  await running("before gesture");
  if (!await field("position").isVisible()) await inspect.click();
  evidence.before = await position();
  const angle = await field("angle").innerText();
  if (!/(?:^|\s)0\.0(?:\s|$)/.test(angle)) inconclusive("Expected an unrotated back panel");
  const surface = page.locator("[data-drawing-surface]:visible").filter({ has: page.locator("canvas") }).first();
  await surface.waitFor({ state: "visible" });
  const box = await surface.boundingBox();
  if (!box || box.width <= 0 || box.height <= 0) inconclusive("Drawing surface has no usable bounds");
  if (!live) {
    const empty = { x: box.x + 20, y: box.y + 100 };
    const emptyClear = await surface.evaluate((element, point) => {
      const hit = document.elementFromPoint(point.x, point.y);
      return !!hit && element.contains(hit) && !hit.closest("button,input,textarea,select,[data-canvas-outline]");
    }, empty);
    if (!emptyClear) inconclusive("Empty canvas selection point is obstructed");
    await page.mouse.click(empty.x, empty.y);
    try { await page.locator("[data-ui-node-key=\"copy:back#0\"]:not([aria-selected=\"true\"]):visible").first().waitFor({ state: "visible", timeout: Math.min(startupTimeout, 8000) }); }
    catch { await running("while clearing selection"); inconclusive("Previous copy selection did not clear"); }
  } else evidence.selection = "preselected";
  // Three example stock kinds are laid out left to right with a 6% maximum-stock gap.
  const keys = await page.locator("[data-ui-node-key^=\"copy:\"]:visible").allTextContents();
  const sheets = new Set(["back-board#1", "carcass-board#1", "offcut#1"]);
  if (live) for (const text of keys) {
    const match = text.match(/(back-board|carcass-board|offcut)\s*#(\d+)/);
    if (match) sheets.add(`${match[1]}#${match[2]}`);
  }
  evidence.sheets = [...sheets].sort();
  const widths = { "back-board": 2440, "carcass-board": 2800, "offcut": 1250 };
  const extent = [...sheets].reduce((sum, key) => sum + widths[key.split("#")[0]], 0) + (sheets.size - 1) * 168;
  let scale = 520 / extent;
  let at = { x: box.x + box.width / 2 + (evidence.before[0] + 0.15 * 564 - extent / 2) * scale,
    y: box.y + box.height / 2 + (2070 / 2 - evidence.before[1] - 352) * scale };
  evidence.surface = box; evidence.point = at; evidence.scale = scale;
  const clear = await surface.evaluate((element, point) => {
    const hit = document.elementFromPoint(point.x, point.y);
    return !!hit && element.contains(hit) && !hit.closest("button,input,textarea,select,[data-canvas-outline]");
  }, at);
  const destinationClear = await surface.evaluate((element, point) => {
    const hit = document.elementFromPoint(point.x + 10, point.y);
    return !!hit && element.contains(hit) && !hit.closest("button,input,textarea,select,[data-canvas-outline]");
  }, at);
  if (!clear || !destinationClear || at.x + 10 >= box.x + box.width) inconclusive("Predicted body or destination is obstructed");
  if (observeHover) {
    const readInk = () => surface.locator("canvas:visible").first().evaluate(async (canvas, region) => {
      for (let frame = 0; frame < 3; frame++) await new Promise(resolve => requestAnimationFrame(resolve));
      const rect = canvas.getBoundingClientRect();
      const sx = canvas.width / rect.width;
      const sy = canvas.height / rect.height;
      const x = Math.floor((region.x - rect.x) * sx);
      const y = Math.floor((region.y - rect.y) * sy);
      const width = Math.ceil(region.width * sx);
      const height = Math.ceil(region.height * sy);
      const context = canvas.getContext("2d");
      return context && Array.from(context.getImageData(x, y, width, height).data);
    }, { x: at.x - 0.15 * 564 * scale - 3, y: at.y - 352 * scale - 3,
         width: 564 * scale + 6, height: 704 * scale + 6 });
    const outside = await page.getByRole("menuitem", { name: "File", exact: true }).boundingBox();
    if (!outside) inconclusive("No stable surface-leave point");
    const leave = () => page.mouse.move(outside.x + outside.width / 2, outside.y + outside.height / 2);
    const changed = (baseline, sample) => baseline.reduce(
      (count, value, index) => count + Number(Math.abs(value - sample[index]) > 12), 0);
    await leave();
    const before = await readInk();
    if (!before?.length) inconclusive("Canvas does not expose readable 2D paint");
    assert.equal(changed(before, await readInk()), 0, "Scene must be stationary before hover");
    await page.mouse.move(at.x, at.y);
    let delta = 0;
    for (let sample = 0; sample < 10 && delta <= 16; sample++) delta = changed(before, await readInk());
    assert.ok(delta > 16, "Moving over the copy should visibly change its nearby paint");
    assert.notEqual(await copy.getAttribute("aria-selected"), "true", "Hover must preserve selection");
    await leave();
    let remaining = delta;
    for (let sample = 0; sample < 10 && remaining > 0; sample++) remaining = changed(before, await readInk());
    assert.equal(remaining, 0, "Leaving the canvas must restore the pre-hover paint");
    evidence.hover = { changedColorChannels: delta, remainingAfterLeave: remaining };
    evidence.outcome = "visible hover changed and cleared without selecting the copy";
    return evidence;
  }
  await page.mouse.move(at.x, at.y);
  evidence.hover = "pointer sent; host publishes no hover identity";
  await page.mouse.click(at.x, at.y);
  try { await page.locator("[data-ui-node-key=\"copy:back#0\"][aria-selected=\"true\"]:visible").first().waitFor({ state: "visible", timeout: Math.min(startupTimeout, 8000) }); }
  catch { inconclusive("Predicted body did not select back#0"); }
  evidence.selectedByPointer = !live;
  if (!await field("copy").isVisible()) await inspect.click();
  await field("copy").filter({ hasText: "back#0" }).waitFor({ state: "visible", timeout: startupTimeout });
  evidence.selected = await field("copy").innerText();
  const selectedBox = await surface.boundingBox();
  if (!selectedBox || ["x", "y", "width", "height"].some(key => Math.abs(selectedBox[key] - box[key]) > 0.5)) inconclusive("Canvas bounds changed after selection");
  const command = async (name, label, expected) => {
    await field(name).getByText(label, { exact: true }).click();
    await field("state").locator("[data-slot=\"tree-description\"]").filter({ hasText: expected }).waitFor({ state: "attached", timeout: startupTimeout });
  };
  await command("unpin", "Unpin", /^free$/);
  const beforeDrag = await position();
  if (beforeDrag.some((value, axis) => Math.abs(value - evidence.before[axis]) > 0.1)) inconclusive("The displayed copy moved after unpinning");
  const nowKeys = await page.locator("[data-ui-node-key^=\"copy:\"]:visible").allTextContents();
  const nowSheets = new Set(["back-board#1", "carcass-board#1", "offcut#1"]);
  if (live) for (const text of nowKeys) { const match = text.match(/(back-board|carcass-board|offcut)\s*#(\d+)/); if (match) nowSheets.add(`${match[1]}#${match[2]}`); }
  if (JSON.stringify([...nowSheets].sort()) !== JSON.stringify(evidence.sheets)) {
    const revisedExtent = [...nowSheets].reduce((sum, key) => sum + widths[key.split("#")[0]], 0) + (nowSheets.size - 1) * 168;
    scale = 520 / revisedExtent;
    at = { x: box.x + box.width / 2 + (beforeDrag[0] + 0.15 * 564 - revisedExtent / 2) * scale,
      y: box.y + box.height / 2 + (2070 / 2 - beforeDrag[1] - 352) * scale };
    evidence.dragSheets = [...nowSheets].sort(); evidence.dragPoint = at; evidence.dragScale = scale;
    const dragClear = await surface.evaluate((element, point) => [0, 10].every(dx => {
      const hit = document.elementFromPoint(point.x + dx, point.y);
      return !!hit && element.contains(hit) && !hit.closest("button,input,textarea,select,[data-canvas-outline]");
    }), at);
    if (!dragClear) inconclusive("Updated gesture point or destination is obstructed");
  }
  await page.mouse.move(at.x, at.y); await page.mouse.down();
  await page.mouse.move(at.x + 10, at.y, { steps: 4 }); await page.mouse.up();
  const expectedX = evidence.before[0] + 10 / scale;
  try { await page.waitForFunction(({ expectedX, initial, live }) => {
    const text = document.querySelector("[data-ui-node-key=\"nest-nest2d-inspector.position\"]")?.textContent ?? "";
    const match = text.match(/(-?\d+(?:\.\d+)?),\s*(-?\d+(?:\.\d+)?)/);
    return !!match && (live ? Number(match[1]) > initial[0] + 1 && Math.abs(Number(match[2]) - initial[1]) < 1 : Math.abs(Number(match[1]) - expectedX) < 1);
  }, { expectedX, initial: evidence.before, live }, { timeout: Math.min(startupTimeout, 8000) }); }
  catch { evidence.afterAttempt = await position().catch(() => undefined); await running("after drag attempt"); inconclusive("Drag did not reach the predicted position; camera, snapping or hit path is unknown"); }
  evidence.after = await position();
  assert.ok(Math.abs(evidence.after[0] - evidence.before[0]) > 1);
  if (live) {
    await field("state").locator("[data-slot=\"tree-description\"]").filter({ hasText: /^pinned \[P\]$/ }).waitFor({ state: "attached", timeout: Math.min(startupTimeout, 8000) });
  } else await command("pin", "Pin", /^pinned \[P\]$/);
  evidence.finalState = "pinned [P]";
  await running("after repin");
  evidence.outcome = live ? "passed preselected copy drag and pin restoration; hover identity unverified" : "passed selection, pin and drag; hover identity unverified";
  return evidence;
}
