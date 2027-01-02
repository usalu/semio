/** 🪟️ Closes a real second canvas and verifies its surviving and newly opened peers. */
import assert from "node:assert/strict";
import { setTimeout as delay } from "node:timers/promises";
import { createCanvas } from "@napi-rs/canvas";
import { canvasPixelsV1 } from "./📷️canvas-picture.mjs";
import { renderedColourBoundsV1, renderedColourTargetV1 } from "./🎯️pixel-target.mjs";
import fixture from "./🧱️pattern-preview.json" with { type: "json" };

const original = "drawing-composite";
const hex = colour => "#" + colour.slice(0, 3).map(channel => channel.toString(16).padStart(2, "0")).join("");
const colours = [hex(fixture.left), hex(fixture.right)];

async function canvasFor(page, id) {
  const row = page.locator(`[data-slot="mode-dock-tab"][data-window-id="${id}"]`);
  const button = row.getByRole("tab");
  await button.waitFor({ state: "visible", timeout: 30000 });
  const panel = await button.getAttribute("aria-controls");
  assert(panel, `Canvas tab ${id} must name its panel`);
  const canvas = page.locator(`[id="${panel}"] [data-ui-node-key="drawing.play.composite"] canvas`).first();
  await canvas.waitFor({ state: "visible", timeout: 30000 });
  return canvas;
}

async function visibleAssets(canvas) {
  let error;
  for (let attempt = 0; attempt < 80; attempt++) {
    try {
      const image = await canvasPixelsV1(canvas);
      for (const colour of colours) {
        const bounds = await renderedColourBoundsV1(image, colour);
        assert(bounds.right - bounds.left >= 2 && bounds.bottom - bounds.top >= 2, `Visible fixture ${colour} is too small`);
      }
      return image;
    } catch (caught) { error = caught; await delay(150); }
  }
  throw error ?? Error("Both imported images must become visible");
}

async function addImage(canvas, colour, drop) {
  const source = createCanvas(64, 64), context = source.getContext("2d");
  context.fillStyle = colour;
  context.fillRect(0, 0, 64, 64);
  await canvas.evaluate((element, { encoded, drop }) => {
    const transfer = new DataTransfer();
    transfer.items.add(new File([Uint8Array.from(atob(encoded), char => char.charCodeAt(0))], `window-${drop[0]}.png`, { type: "image/png" }));
    const bounds = element.getBoundingClientRect();
    const clientX = bounds.left + drop[0] * bounds.width, clientY = bounds.top + drop[1] * bounds.height;
    for (const type of ["dragover", "drop"]) element.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer, clientX, clientY }));
  }, { encoded: source.toBuffer("image/png").toString("base64"), drop });
}

async function openDuplicate(page, modifier, previous) {
  await page.locator(`[data-slot="mode-dock-tab"][data-window-id="${original}"] [role="tab"]`).click();
  await page.keyboard.press(`${modifier}+Shift+n`);
  await page.waitForFunction(({ previous }) => [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-window-id^="drawing-composite-"]')].some(node => !previous.includes(node.getAttribute("data-window-id"))), { previous }, { timeout: 30000 });
  const ids = await page.locator('[data-slot="mode-dock-tab"][data-window-id^="drawing-composite-"]').evaluateAll(nodes => nodes.map(node => node.getAttribute("data-window-id")));
  const added = ids.filter(id => id && !previous.includes(id));
  assert.equal(added.length, 1, "Exactly one new canvas window must open");
  return added[0];
}

export async function canvasRetirementJourneyV1(draw, modifier) {
  await draw.key(`${modifier}+0`);
  await addImage(draw.canvas, colours[0], [0.40, 0.42]);
  await draw.counts(1);
  await addImage(draw.canvas, colours[1], [0.55, 0.48]);
  await draw.counts(2);
  const saved = JSON.parse(await draw.saved());
  assert.equal(saved.layers.filter(layer => layer.kind === "image").length, 2, "Two image layers must persist");
  assert(saved.assets && Object.keys(saved.assets).length >= 2, "Both distinct source images must persist");
  await visibleAssets(draw.canvas);

  const first = await openDuplicate(draw.page, modifier, []);
  const secondary = await canvasFor(draw.page, first);
  const primary = await canvasFor(draw.page, original);
  await visibleAssets(primary);
  await visibleAssets(secondary);
  await draw.page.locator(`[data-slot="mode-dock-tab"][data-window-id="${first}"] [data-slot="mode-dock-tab-close"]`).click();
  await draw.page.locator(`[data-slot="mode-dock-tab"][data-window-id="${first}"]`).waitFor({ state: "detached", timeout: 30000 });
  const survived = await visibleAssets(await canvasFor(draw.page, original));
  await draw.key("v");
  await draw.click(await renderedColourTargetV1(survived, colours[0]));
  await draw.counts(2, 1);

  const next = await openDuplicate(draw.page, modifier, [first]);
  assert.notEqual(next, first, "The shell opens a fresh window identity");
  await visibleAssets(await canvasFor(draw.page, original));
  await visibleAssets(await canvasFor(draw.page, next));
  const after = JSON.parse(await draw.saved());
  assert.deepEqual(after.layers, saved.layers, "Window retirement must not change either image layer");
  assert.deepEqual(after.assets, saved.assets, "Window retirement must not change either image asset");
  return { closedWindow: first, reopenedWindow: next, imageLayers: 2 };
}
