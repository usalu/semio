/** 📏️ Commits a Box from a measured axis preview through trusted viewport input. */
import assert from "node:assert/strict";
import { boxFootprint, boxHeight } from "./box-preview-footprint.mjs";
import { shape, sleep } from "./checks-lib.mjs";
import { REFERENCE } from "./drawn-points.mjs";

async function observeBox(page, point) {
  return page.locator(shape).evaluate((host, point) => {
    const active = document.activeElement;
    const inputs = [...host.closest("#cad-play-shape").querySelectorAll('input, [contenteditable="true"]')]
      .filter(node => node.getClientRects().length > 0)
      .map(node => ({ label: node.getAttribute("aria-label") ?? node.getAttribute("placeholder"), value: node.value, focused: node === active }));
    const preview = JSON.parse(host.dataset.engagementPreviewJson ?? "[]");
    const interaction = JSON.parse(host.dataset.interactionJson ?? "{}");
    const top = point && document.elementFromPoint(point.x, point.y);
    return {
      step: host.closest("#cad-play-shape").querySelector('[data-slot="window-tool-step-text"]')?.textContent?.trim(),
      focused: active && { tag: active.tagName, slot: active.closest("[data-slot]")?.getAttribute("data-slot") },
      inputs,
      projection: JSON.parse(host.dataset.viewportCameraJson ?? "{}")?.projection,
      pointerSurface: host.dataset.surfaceId,
      hit: top && { tag: top.tagName, slot: top.closest("[data-slot]")?.getAttribute("data-slot"), viewport: top.closest("[data-engagement-viewport]")?.getAttribute("data-surface-id") },
      extension: { axis: interaction.pointerAxis, state: interaction.state, preview: preview.filter(item => item.kind === "box-preview" || item.kind === "linear-handle") },
    };
  }, point);
}

async function sample(page, viewport, point, eventType) {
  const reachable = await viewport.evaluate((host, { point, eventType }) => {
    const top = document.elementFromPoint(point.x, point.y);
    if (top?.closest("[data-engagement-viewport]") !== host || top.closest("button, [role=button], [data-slot=drag-handle]")) return false;
    window.__cadBoxPointer = null;
    host.addEventListener(eventType, event => {
      window.__cadBoxPointer = { trusted: event.isTrusted, type: event.pointerType, x: event.clientX, y: event.clientY };
    }, { capture: true, once: true });
    return true;
  }, { point, eventType });
  if (!reachable) return null;
  if (eventType === "pointermove") await page.mouse.raw.move(point.x, point.y);
  else await page.mouse.raw.click(point.x, point.y);
  return page.evaluate(() => window.__cadBoxPointer);
}

function shapePoint(area, x, y) {
  const [reference] = REFERENCE;
  const scale = area.height / reference.height;
  return {
    x: Math.round(area.x + area.width / 2 + (x - reference.x - reference.width / 2) * scale),
    y: Math.round(area.y + area.height / 2 + (y - reference.y - reference.height / 2) * scale),
  };
}

function assertTrustedMouse(event, point, label) {
  assert.deepEqual({ trusted: event?.trusted, type: event?.type }, { trusted: true, type: "mouse" }, label);
  assert.ok(Math.abs(event.x - point.x) <= 0.5 && Math.abs(event.y - point.y) <= 0.5,
    `${label}: expected viewport point ${JSON.stringify(point)}, received ${JSON.stringify(event)}`);
}

export async function finishBoxWithPointer(test, corner, initial, readIds) {
  const { page } = test;
  const viewport = page.locator(shape);
  const original = new Set(initial);
  assert.equal(original.size, initial.length);
  const area = await viewport.boundingBox();
  assert.ok(area?.width && area?.height, "The Shape viewport must have a drawing area");
  const evidence = { corner, initial: await observeBox(page, shapePoint(area, corner.x, corner.y)), samples: [] };
  const nearby = [[0, -40], [0, -68], [28, -80], [0, 40], [28, 72]].map(([dx, dy]) => shapePoint(area, corner.x + dx, corner.y + dy));
  const inside = [[0.35, 0.38], [0.35, 0.62], [0.55, 0.38], [0.55, 0.62]].map(([x, y]) => ({
    x: Math.round(area.x + x * area.width), y: Math.round(area.y + y * area.height),
  }));
  const heightPrompt = /click or type the height|looking along the drag axis/iu;
  const heightAtStart = boxHeight(evidence.initial.extension.preview);
  try {
    assert.match(evidence.initial.step ?? "", heightPrompt, "The second corner must reach the Box height step");
    for (const point of [...nearby, ...inside]) {
      const motion = await sample(page, viewport, point, "pointermove");
      const witness = { point, motion };
      evidence.samples.push(witness);
      if (!motion?.trusted) {
        witness.observed = await observeBox(page, point);
        continue;
      }
      assertTrustedMouse(motion, point, "Expected a real mouse move on the Box viewport");
      const deadline = Date.now() + 1800;
      do {
        witness.observed = await observeBox(page, point);
        witness.height = boxHeight(witness.observed.extension.preview);
        if (heightPrompt.test(witness.observed.step ?? "") && witness.height !== null
          && (heightAtStart === null || Math.abs(witness.height - heightAtStart) > 1e-6)) break;
        await sleep(100);
      } while (Date.now() < deadline);
      if (witness.height === null || !heightPrompt.test(witness.observed.step ?? "")
        || (heightAtStart !== null && Math.abs(witness.height - heightAtStart) <= 1e-6)) continue;
      assertTrustedMouse(await sample(page, viewport, point, "pointerdown"), point, "Expected a real height click on the Box viewport");
      evidence.appliedHeight = { point, height: witness.height, footprint: boxFootprint(witness.observed.extension.preview) };
      break;
    }
    assert.ok(evidence.appliedHeight, "No trusted pointer move produced a finite nonzero Box height");
    let confirmed = false;
    const deadline = Date.now() + 15000;
    do {
      const ids = await readIds();
      const added = ids?.filter(id => !original.has(id)) ?? [];
      if (ids?.length === initial.length + 1 && added.length === 1 && initial.every(id => ids.includes(id))) return { ids, ...evidence.appliedHeight };
      evidence.finalStep = await test.step();
      if (!confirmed && /press Enter to create the box/iu.test(evidence.finalStep)) {
        confirmed = true;
        await page.keyboard.press("Enter");
      }
      await sleep(100);
    } while (Date.now() < deadline);
    throw new Error("Trusted Box height click did not commit exactly one new object");
  } catch (error) {
    evidence.final = await observeBox(page).catch(() => null);
    console.error(JSON.stringify({ boxHeightWitness: evidence }));
    throw error;
  }
}
