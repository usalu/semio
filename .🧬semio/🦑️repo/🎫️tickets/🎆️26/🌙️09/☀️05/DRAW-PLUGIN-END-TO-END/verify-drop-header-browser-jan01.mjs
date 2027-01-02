import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [drawBrowser, bundle, fixturePath] = process.argv.slice(2);
const require = createRequire(pathToFileURL(resolve(drawBrowser, "🧭️journeys.mjs")));
const { chromium, webkit } = require("playwright");
const sharp = require("sharp");
const fixture = JSON.parse(await readFile(fixturePath, "utf8"));
const pixel = [12, 88, 208, 255];
const png = await sharp({ create: { width: 1200, height: 800, channels: 4, background: { r: pixel[0], g: pixel[1], b: pixel[2], alpha: 1 } } }).png().toBuffer();
const source = await readFile(bundle, "utf8");
for (const engine of [chromium, webkit]) {
  const instance = await engine.launch();
  try {
    const page = await instance.newPage();
    await page.setContent("<main></main>");
    await page.addScriptTag({ type: "module", content: source + "\nwindow.routeFile = routeMediaFilesV1;" });
    await page.waitForFunction(() => window.routeFile);
    const result = await page.evaluate(async ({ bytes, fixture }) => {
      const file = new File([new Uint8Array(bytes)], fixture.name, { lastModified: fixture.lastModified });
      const typedPort = { action: "importImage", mimeTypes: [fixture.mimeType], maximumBytes: file.size };
      let firstReads = 0, secondReads = 0;
      const slice = file.slice.bind(file);
      file.slice = (...args) => { firstReads++; return slice(...args); };
      const [result] = await Promise.all([window.routeFile([typedPort], [file]), window.routeFile([typedPort], [file])]);
      const typed = result.groups[0].files[0];
      const next = typed.slice.bind(typed);
      typed.slice = (...args) => { secondReads++; return next(...args); };
      const refused = await window.routeFile([{ ...typedPort, maximumBytes: fixture.stricterBytes }], [typed]);
      const accepted = await window.routeFile([typedPort], [typed]);
      const image = await createImageBitmap(accepted.groups[0].files[0]);
      try {
        const sample = new OffscreenCanvas(1, 1).getContext("2d");
        sample.drawImage(image, 0, 0);
        return { reads: [firstReads, secondReads], name: typed.name, type: typed.type, modified: typed.lastModified, size: [image.width, image.height], pixel: Array.from(sample.getImageData(0, 0, 1, 1).data), limit: refused.refused[0]?.maximumBytes };
      } finally { image.close(); }
    }, { bytes: Array.from(png), fixture });
    assert.deepEqual(result, { reads: fixture.expectedReads, name: fixture.name, type: fixture.mimeType, modified: fixture.lastModified, size: [1200, 800], pixel, limit: fixture.stricterBytes });
    console.log(engine.name(), JSON.stringify(result));
  } finally { await instance.close(); }
}
