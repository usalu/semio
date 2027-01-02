import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [drawBrowser, module, output] = process.argv.slice(2);
const require = createRequire(pathToFileURL(resolve(drawBrowser, "🧭️journeys.mjs")));
const { chromium } = require("playwright");
const sharp = require("sharp");
await mkdir(output, { recursive: true });
const file = resolve(output, "probe.png");
const reference = [18, 147, 213, 255];
await sharp({ create: { width: 7, height: 5, channels: 4, background: { r: reference[0], g: reference[1], b: reference[2], alpha: 1 } } }).png().toFile(file);
const source = await readFile(module, "utf8");
const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  const canvas = '<canvas width="250" height="120" data-drawing-surface></canvas>';
  await page.setContent('<section id="draw" data-slot="window">' + canvas + '</section><aside id="outside">Outside owned window</aside>');
  await page.addScriptTag({ type: "module", content: source + `
    window.dropRecords = [];
    const scope = document.querySelector("#draw");
    installNaturalFileDropV1(window, async file => window.dropRecords.push({ fallback: file.name }), async (files, target, client) => {
      const file = files[0];
      if (!file) return;
      const image = await createImageBitmap(file);
      try {
        const sample = new OffscreenCanvas(1, 1).getContext("2d");
        sample.drawImage(image, 0, 0);
        window.dropRecords.push({ name: file.name, size: [image.width, image.height], pixel: Array.from(sample.getImageData(0, 0, 1, 1).data), target: target.tagName, client });
      } finally { image.close(); }
    }, undefined, undefined, target => scope.contains(target));
    window.dropReady = true;` });
  await page.waitForFunction(() => window.dropReady);
  const remote = await page.context().newCDPSession(page);
  try {
    const data = { items: [], files: [file], dragOperationsMask: 1 };
    const drop = async (target, marked) => {
      const box = await page.locator(target).boundingBox();
      const x = Math.round(box.x + box.width / 2), y = Math.round(box.y + box.height / 2);
      for (const type of ["dragEnter", "dragOver"]) await remote.send("Input.dispatchDragEvent", { type, x, y, data });
      assert.equal(await page.locator("#draw").getAttribute("data-file-drop-target") !== null, marked);
      await remote.send("Input.dispatchDragEvent", { type: "drop", x, y, data });
      return { x, y };
    };
    await drop("#outside", false);
    assert.deepEqual(await page.evaluate(() => window.dropRecords), []);
    const client = await drop("canvas", true);
    await page.waitForFunction(() => window.dropRecords.length === 1);
    assert.deepEqual(await page.evaluate(() => window.dropRecords), [{ name: "probe.png", size: [7, 5], pixel: reference, target: "CANVAS", client }]);
    assert.equal(await page.locator("#draw").getAttribute("data-file-drop-target"), null);
    console.log("Authored drop handler accepts the trusted file on the owned canvas, clears highlighting, and rejects the unowned target");
  } finally { await remote.detach(); }
} finally { await browser.close(); }
