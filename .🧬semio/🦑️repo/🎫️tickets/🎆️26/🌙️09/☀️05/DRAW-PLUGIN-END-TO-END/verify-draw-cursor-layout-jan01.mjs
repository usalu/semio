import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const [drawBrowser, bundle, fixturePath] = process.argv.slice(2);
const require = createRequire(pathToFileURL(resolve(drawBrowser, "🧭️journeys.mjs")));
const { chromium, webkit } = require("playwright");
const fixture = JSON.parse(await readFile(fixturePath, "utf8"));
const source = await readFile(bundle, "utf8");
for (const engine of [chromium, webkit]) {
  const instance = await engine.launch();
  try {
    const page = await instance.newPage();
    await page.setContent('<canvas id="surface" style="position:absolute;cursor:auto"></canvas>');
    await page.evaluate(async encoded => {
      const cursor = await import("data:text/javascript;base64," + encoded);
      window.makeCursorTracker = cursor.createCanvasCursorTrackerV1;
    }, Buffer.from(source).toString("base64"));
    const origin = await page.evaluate(fixture => {
      const host = document.querySelector("#surface");
      for (const [name, value] of Object.entries(fixture.rect)) host.style[name] = value + "px";
      const rect = host.getBoundingClientRect();
      let camera = fixture.camera, zones = [], reads = 0, moves = 0;
      const nativeRead = host.getBoundingClientRect.bind(host);
      host.getBoundingClientRect = () => { reads++; return nativeRead(); };
      const tracker = window.makeCursorTracker(() => host, () => camera, () => zones);
      host.addEventListener("pointermove", event => { if (event.isTrusted) { moves++; tracker.move(event.clientX, event.clientY); } });
      window.cursorProbe = {
        publish: () => { zones = [fixture.zone]; tracker.refresh(); },
        pan: () => { camera = { ...camera, x: camera.x + 10 }; tracker.refresh(); },
        state: () => ({ moves, reads, cursor: getComputedStyle(host).cursor }),
      };
      const worldToClient = new DOMMatrix().translate(rect.left + rect.width / 2, rect.top + rect.height / 2)
        .scale(camera.zoom).translate(-camera.x, -camera.y);
      const point = new DOMPoint(fixture.zone.x, fixture.zone.y).matrixTransform(worldToClient);
      return [point.x, point.y];
    }, fixture);
    assert.deepEqual(origin, fixture.point);
    const [x, y] = origin;
    await page.mouse.move(x - 70, y);
    await page.mouse.move(x, y, { steps: fixture.uncoveredMoves });
    const idle = await page.evaluate(() => window.cursorProbe.state());
    assert(idle.moves > 0);
    assert.deepEqual([idle.reads, idle.cursor], [0, "auto"]);
    const active = await page.evaluate(() => { window.cursorProbe.publish(); return window.cursorProbe.state(); });
    assert.deepEqual([active.reads, active.cursor], [1, fixture.zone.cursor]);
    const moved = await page.evaluate(() => { window.cursorProbe.pan(); return window.cursorProbe.state(); });
    assert.deepEqual([moved.reads, moved.cursor], [2, "auto"]);
    console.log(engine.name(), JSON.stringify({ idle, active, moved }));
  } finally { await instance.close(); }
}
