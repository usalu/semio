import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";
const [root, origin, output] = process.argv.slice(2);
const url = name => pathToFileURL(resolve(root, name));
const { chromium } = createRequire(url("🧭️journeys.mjs"))("playwright");
const { cropFixturePngV1 } = await import(url("✂️crop-pixels.mjs"));
const fixture = JSON.parse(await readFile(url("✂️crop-pixels.json"), "utf8"));
const png = await cropFixturePngV1(fixture);
await mkdir(output, { recursive: true });
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
try {
  for (const kind of ["synthetic", "native"]) {
    const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
    try {
      page.on("pageerror", error => console.log("pageerror", error.message));
      page.on("console", event => { if (["error", "warning"].includes(event.type())) console.log(event.type(), event.text()); });
      await page.addInitScript(() => {
        window.drawDropProbe = [];
        for (const kind of ["dragenter", "dragover", "drop"]) addEventListener(kind, event => {
          const files = Array.from(event.dataTransfer?.files ?? [], file => file.name);
          const record = { kind, files, trusted: event.isTrusted, types: [...event.dataTransfer.types], target: event.target.closest("[data-drawing-surface]")?.getAttribute("data-surface-id") };
          window.drawDropProbe.push(record);
          queueMicrotask(() => { record.prevented = event.defaultPrevented; });
        }, true);
      });
      await page.goto(new URL("?plugin=draw&lang=en", origin).href, { waitUntil: "domcontentloaded" });
      await page.waitForFunction(() => document.documentElement.dataset.semioOsReady, undefined, { timeout: 90000 });
      const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
      await canvas.waitFor({ timeout: 30000 });
      const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
      const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
      if (!await status.isVisible()) await engagement.click({ timeout: 15000 });
      await page.waitForFunction(() => {
        const node = document.querySelector('[data-surface-role="editor"] [data-drawing-surface] canvas');
        if (!node) return false;
        const box = node.getBoundingClientRect();
        return document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2) === node;
      }, undefined, { timeout: 10000 });
      const box = await canvas.boundingBox();
      assert(box);
      const { x, y, matches } = await canvas.evaluate(el => {
        const rect = el.getBoundingClientRect();
        const match = [];
        for (const ry of [.5, .4, .6, .3, .7, .2, .8]) for (const rx of [.5, .4, .6, .3, .7, .2, .8]) {
          const x = rect.x + rect.width * rx, y = rect.y + rect.height * ry;
          const hit = document.elementFromPoint(x, y);
          match.push({ x, y, canvas: hit === el, target: hit?.tagName, slot: hit?.closest("[data-slot]")?.getAttribute("data-slot") });
        }
        return { ...match.find(entry => entry.canvas), matches: match.slice(0, 7) };
      });
      console.log("hit", JSON.stringify({ x, y, matches }));
      assert(Number.isFinite(x) && Number.isFinite(y), "A real hit on the drawing canvas is required");
      if (kind === "synthetic") {
        await canvas.evaluate((el, { png, x, y }) => {
          const bytes = Uint8Array.from(atob(png), char => char.charCodeAt(0));
          const transfer = new DataTransfer();
          transfer.items.add(new File([bytes], "crop-fixture.png", { type: "image/png" }));
          for (const type of ["dragenter", "dragover", "drop"]) el.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: x, clientY: y }));
        }, { png: png.toString("base64"), x, y });
      } else {
        const path = resolve(output, "crop-fixture.png");
        await writeFile(path, png);
        const remote = await page.context().newCDPSession(page);
        for (const type of ["dragEnter", "dragOver", "drop"]) await remote.send("Input.dispatchDragEvent", { type, x, y, data: { items: [], files: [path], dragOperationsMask: 1 } });
        await remote.detach();
      }
      const panel = page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.artifact"]').first();
      if (!await panel.isVisible()) await page.locator('button[id="framework.panel.artifact"]').first().click();
      const imported = await panel.getByText(/^crop-fixture(?:\.png)?$/).first().waitFor({ timeout: 8000 }).then(() => true, () => false);
      console.log("drop-result", JSON.stringify({ kind, imported, events: await page.evaluate(() => window.drawDropProbe) }));
      await delay(50);
    } finally { await page.close(); }
  }
} finally { await browser.close(); }
