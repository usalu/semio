/** 🌐️ Verifies ordered key delivery using trusted browser keyboard input. */
import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { test } from "node:test";
import { chromium, webkit } from "playwright";
import fixture from "./held-canvas-browser-sequence-jan01.json" with { type: "json" };

for (const engine of [chromium, webkit]) {
  test(`${engine.name()} preserves keyboard gestures and settles a lost nudge release`, { timeout: 18000 }, async () => {
    const script = await readFile(new URL("./🗑️generated/held-canvas-browser/held-canvas.js", import.meta.url));
    const server = createServer((request, response) => {
      if (["/", "/?nudge=1", "/?retained=1"].includes(request.url)) {
        response.writeHead(200, { "Content-Type": "text/html" }).end('<!doctype html><meta charset="utf-8"><div id="app"></div><script type="module" src="/held-canvas.js"></script>');
      } else if (request.url === "/held-canvas.js") {
        response.writeHead(200, { "Content-Type": "text/javascript" }).end(script);
      } else {
        response.writeHead(404).end();
      }
    });
    let browser;
    try {
      server.listen(0, "127.0.0.1");
      await once(server, "listening");
      browser = await engine.launch({ timeout: 10000, ...(engine === chromium ? { channel: "chrome" } : {}) });
      const page = await browser.newPage();
      const errors = [];
      page.on("pageerror", error => errors.push(error.message));
      await page.clock.install();
      await page.goto(`http://127.0.0.1:${server.address().port}/`);
      try { await page.locator("#canvas").focus({ timeout: 5000 }); }
      catch (error) { throw new Error(`The Draw shell fixture did not mount: ${errors.join(", ")}`, { cause: error }); }
      await page.keyboard.press("r");
      for (const key of fixture.keys) await page.keyboard.press(key);
      const relevant = () => ({ writes: window.observation.writes, types: window.observation.types.filter(type => !type.endsWith(":Shift") && type !== "up:Enter") });
      const expected = observation => ({ writes: observation.writes, types: observation.types.filter(type => !type.endsWith(":Shift") && type !== "up:Enter") });
      assert.deepEqual(await page.evaluate(relevant), expected(fixture.before));
      await page.evaluate(() => window.publishTool());
      await page.waitForFunction(count => window.observation.writes.length === count, fixture.after.writes.length, { timeout: 5000 });
      assert.deepEqual(await page.evaluate(relevant), expected(fixture.after));
      assert.equal(await page.locator("[data-canvas-keyboard-cursor]").getAttribute("data-canvas-keyboard-cursor"), "up");

      await page.goto(`http://127.0.0.1:${server.address().port}/?nudge=1`);
      await page.locator("#nudge").focus({ timeout: 5000 });
      const nudge = () => page.evaluate(() => window.nudgeObservation());
      assert.deepEqual(await nudge(), { moves: [], held: false, red: 0 });
      await page.keyboard.down("ArrowRight");
      await page.keyboard.down("ArrowUp");
      await page.keyboard.up("ArrowRight");
      await page.clock.runFor(500);
      const preview = await nudge();
      assert.equal(preview.held, true);
      assert(preview.red > 20, "The canvas paints the uncommitted translation");
      assert.deepEqual(preview.moves, []);
      await page.clock.runFor(1900);
      assert.deepEqual(await nudge(), { moves: [{ action: "translateSelection", args: { ids: ["shape"], dx: 1, dy: -1, free: true } }], held: false, red: 0 });
      await page.keyboard.up("ArrowUp");
      await page.clock.runFor(500);
      assert.equal((await nudge()).moves.length, 1, "A late release must not send another move");

      const response = await page.goto(`http://127.0.0.1:${server.address().port}/?retained=1`);
      assert.equal(response.status(), 200);
      try { await page.locator("#retained").focus({ timeout: 5000 }); }
      catch (error) {
        const state = await page.evaluate(() => ({ url: location.href, app: document.getElementById("app")?.innerHTML }));
        throw new Error(`The retained shell fixture did not mount: ${JSON.stringify({ state, errors })}`, { cause: error });
      }
      const retained = () => page.evaluate(() => window.retainedObservation());
      await page.keyboard.down("ArrowRight");
      await page.clock.runFor(1200);
      await page.keyboard.down("ArrowRight");
      await page.clock.runFor(1500);
      assert.deepEqual(await retained(), { steps: [{ hold: "step", times: 1 }, { hold: "step", times: 1 }], held: true });
      await page.clock.runFor(800);
      assert.deepEqual(await retained(), { steps: [{ hold: "step", times: 1 }, { hold: "step", times: 1 }, { hold: "commit" }], held: false });
      await page.keyboard.up("ArrowRight");
      await page.clock.runFor(500);
      assert.equal((await retained()).steps.length, 3);
      assert.deepEqual(errors, []);
    } finally {
      try { await browser?.close(); } finally { server.close(); }
    }
  });
}
