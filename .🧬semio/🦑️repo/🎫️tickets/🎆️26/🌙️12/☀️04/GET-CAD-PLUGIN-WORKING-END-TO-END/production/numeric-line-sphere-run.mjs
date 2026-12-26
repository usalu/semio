import assert from "node:assert/strict";
import { close, session, sleep } from "./checks-lib.mjs";

const url = process.argv[2];
const requireKeyboard = process.argv.includes("--require-keyboard");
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

async function waitForGeometry(s, before, milliseconds = 6000) {
  const end = Date.now() + milliseconds;
  while (Date.now() < end) {
    const objects = await s.snap();
    const added = objects.filter(object => !before.some(old => old.id === object.id));
    if (added.length) return added;
    await sleep(100);
  }
  return [];
}

async function draw({ tool, key, value, first, second }) {
  const s = await session(url);
  try {
    await s.open();
    await s.newDocument();
    const before = await s.snap();
    await s.search(tool);
    const started = await observe(s);
    await s.click(...first);
    await sleep(500);
    const picked = await observe(s);
    let numeric = { attempted: false };
    if (picked.step !== started.step) {
      const readoutBefore = await observe(s);
      await s.page.keyboard.press(key);
      if (requireKeyboard && tool === "sphere") {
        await s.page.locator('#cad-play-shape [data-slot="window-tool-value"][aria-pressed="true"]')
          .filter({ hasText: /^Diameter:/u }).waitFor({ timeout: 3500 });
      }
      await s.page.keyboard.type(value);
      await sleep(400);
      const readoutAfter = await observe(s);
      await s.page.keyboard.press("Enter");
      await sleep(700);
      numeric = { attempted: true, key, value, before: readoutBefore, afterTyping: readoutAfter, afterEnter: await observe(s) };
    }
    let added = await waitForGeometry(s, before, 1200);
    if (requireKeyboard) {
      assert.equal(numeric.attempted, true, tool + " did not reach its numeric step");
      if (tool === "sphere") assert.equal(added.length, 1, "Diameter shortcut did not commit a sphere");
      if (tool === "line") assert.match([...numeric.afterEnter.status, ...numeric.afterEnter.annotations].join(" "), /locked at 37(?:[.,]0)?/u);
    }
    if (!added.length && second) {
      await s.click(...second);
      added = await waitForGeometry(s, before);
    }
    if (requireKeyboard) assert.ok(added.some(object => object.geometry !== null), tool + " has no committed geometry");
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
    await close();
  }
}

await draw({ tool: "line", key: "n", value: "37", first: [90, 330], second: [180, 330] });
await draw({ tool: "sphere", key: "d", value: "2.75", first: [90, 330], second: [145, 330] });
