import assert from "node:assert/strict";
import { close, session, sleep } from "./checks-lib.mjs";
import { clickShapeViewport, shapeViewportHits } from "./drawn-points.mjs";

const url = process.argv[2];
const requireKeyboard = process.argv.includes("--require-keyboard");
const finishPoints = [[0.71, 0.64], [0.66, 0.51], [0.66, 0.72], [0.35, 0.7]];
if (!url) throw new Error("usage: numeric-line-sphere-run.mjs <url>");

async function observe(s) {
  const view = await s.page.locator("#cad-play-shape .semio-world-3d-host").evaluate(host => ({
    annotations: [...host.closest("[data-slot='window-body']").querySelectorAll("[data-slot='world-annotation-list'] li")].map(node => node.textContent.trim()),
    preview: host.dataset.engagementPreviewJson ?? "",
    activeInput: document.activeElement?.tagName === "INPUT" ? document.activeElement.value : null,
  }));
  return {
    step: await s.step(),
    status: await s.page.locator("#cad-play-shape [data-slot='engagement-status-item']").allTextContents(),
    ...view,
    objectCount: await s.count(),
  };
}

async function waitForGeometry(s, before, milliseconds = 20000) {
  const end = Date.now() + milliseconds;
  const existing = new Set(before.map(object => object.id));
  while (Date.now() < end) {
    const objects = await s.snap(undefined, { allowUnmounted: true });
    const added = objects?.filter(object => !existing.has(object.id));
    if (added?.length) return added;
    await sleep(100);
  }
  return [];
}

async function draw({ tool, key, value, second }) {
  const s = await session(url);
  try {
    await s.open();
    if (!process.argv.includes("--reuse-example")) await s.newDocument();
    await s.interaction(tool);
    await s.page.locator("#cad-play-shape [data-slot=window-tool-step-text]").first().waitFor({ state: "visible", timeout: 10000 });
    const before = await s.snap();
    const started = await observe(s);
    const viewport = s.page.locator("#cad-play-shape [data-engagement-viewport]");
    const points = await viewport.evaluate(surface => {
      const area = surface.getBoundingClientRect();
      return [[90, 330], ...[[0.25, 0.35], [0.35, 0.55], [0.6, 0.5]].map(([x, y]) => [area.left + x * area.width, area.top + y * area.height])]
        .filter(([x, y]) => document.elementFromPoint(x, y)?.closest("[data-engagement-viewport]") === surface);
    });
    assert(points.length, "the first click must target the Shape viewport");
    let reached = started.step;
    for (const point of points) {
      await s.page.mouse.raw.move(...point);
      await sleep(350);
      await s.page.mouse.raw.click(...point);
      await s.page.waitForFunction(previous => {
        const prompt = document.querySelector("#cad-play-shape [data-slot=window-tool-step-text]")?.innerText;
        return Boolean(prompt && prompt !== previous);
      }, started.step, { timeout: 2400 }).catch(() => undefined);
      reached = await s.step();
      console.log(JSON.stringify({ tool, point, initialStep: started.step, pickedStep: reached }));
      if (reached !== started.step) break;
    }
    const picked = await observe(s);
    let numeric = { attempted: false };
    if (picked.step !== started.step) {
      const readoutBefore = await observe(s);
      await s.page.keyboard.press(key);
      if (requireKeyboard && tool === "sphere") {
        await s.page.locator('#cad-play-shape [data-slot="window-tool-value"][aria-pressed="true"]')
          .filter({ hasText: /^Diameter:/u }).waitFor({ timeout: 3500 });
      }
      await s.page.keyboard.type(value, { delay: 120 });
      await s.page.waitForFunction(expected => {
        const field = document.querySelector("#cad-play-shape [data-slot=window-interaction-line] input");
        return field?.value === expected;
      }, value, { timeout: 10000 });
      await sleep(400);
      const readoutAfter = await observe(s);
      if (tool === "line") console.log(JSON.stringify({ tool, beforeLock: await shapeViewportHits(s.page, points[0], finishPoints) }));
      await s.page.keyboard.press("Enter");
      if (tool === "line") await s.page.locator("#cad-play-shape").getByText(/locked at 37(?:[.,]0)?/u).first().waitFor({ state: "visible", timeout: 10000 });
      else await sleep(700);
      numeric = { attempted: true, key, value, before: readoutBefore, afterTyping: readoutAfter, afterEnter: await observe(s) };
      console.log(JSON.stringify({ tool, numeric }));
    }
    let added = await waitForGeometry(s, before, 1200);
    if (requireKeyboard) {
      assert.equal(numeric.attempted, true, tool + " did not reach its numeric step");
      if (tool === "sphere") assert.equal(added.length, 1, "Diameter shortcut did not commit a sphere");
      if (tool === "line") assert.match([...numeric.afterEnter.status, ...numeric.afterEnter.annotations].join(" "), /locked at 37(?:[.,]0)?/u);
    }
    if (!added.length && second) {
      if (tool === "line") console.log(JSON.stringify({ tool, afterLock: await shapeViewportHits(s.page, points[0], finishPoints) }));
      const finish = await clickShapeViewport(s.page, second, finishPoints);
      console.log(JSON.stringify({ tool, finish }));
      added = await waitForGeometry(s, before);
    }
    if (requireKeyboard) {
      assert.ok(added.some(object => object.geometry !== null), tool + " has no committed geometry");
      const originalIds = new Set(before.map(object => object.id));
      assert.deepEqual((await s.snap()).filter(object => originalIds.has(object.id)), before, tool + " changed preexisting drawing geometry");
    }
    const result = {
      tool,
      started,
      afterFirstPick: picked,
      numeric,
      added: added.map(object => ({ id: object.id, geometryPresent: object.geometry !== null, geometry: object.geometry, position: object.position })),
      editorStopped: await s.stopped(),
      logs: s.logs,
    };
    console.log(JSON.stringify(result));
  } finally {
    await s.close();
  }
}

const cases = [
  { tool: "line", key: "l", value: "37", second: [180, 330] },
  { tool: "sphere", key: "d", value: "2.75", second: [145, 330] },
];
for (const test of cases) {
  try { await draw(test); }
  catch (error) {
    console.error(test.tool + ": " + error.stack);
    process.exitCode = 1;
  }
}

await close();
