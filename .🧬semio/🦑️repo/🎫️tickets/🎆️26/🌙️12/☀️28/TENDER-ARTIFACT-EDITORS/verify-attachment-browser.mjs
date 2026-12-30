import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { stripTypeScriptTypes } from "node:module";
import { chromium } from "playwright";

const directory = "✏️s/🔌️plugins/📑️tender";
const fixture = JSON.parse(await readFile(directory + "/🧪️tests/attachment-preview.json", "utf8"));
const bundle = stripTypeScriptTypes(await readFile(directory + "/attachment-preview.ts", "utf8"));
const html = '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'; script-src \'self\'; img-src \'self\' blob:"><div id="preview"></div>';
const server = createServer((req, res) => {
  if (req.url === "/preview.js") res.writeHead(200, { "content-type": "text/javascript" }).end(bundle);
  else if (req.url === "/") res.writeHead(200, { "content-type": "text/html" }).end(html);
  else res.writeHead(404).end();
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
let browser;
try {
  browser = await chromium.launch({ channel: process.env.CHROME_CHANNEL || "chrome" });
  const page = await browser.newPage();
  const external = [];
  const host = `http://127.0.0.1:${server.address().port}`;
  page.on("request", (req) => { if (!req.url().startsWith(host) && !req.url().startsWith("blob:")) external.push(req.url()); });
  await page.goto(host);
  for (const sample of fixture.images) {
    const measured = await page.evaluate(async (sample) => {
      const { previewAttachment } = await import("/preview.js");
      const pane = document.querySelector("#preview");
      await previewAttachment(pane, sample.name, Uint8Array.from(atob(sample.bytes), (v) => v.charCodeAt(0)), false, new AbortController().signal);
      const img = pane.querySelector("img");
      const canvas = document.createElement("canvas");
      const ctx = canvas.getContext("2d");
      ctx.drawImage(img, 0, 0);
      return [img.naturalWidth, img.naturalHeight, ctx.getImageData(0, 0, 1, 1).data[3]];
    }, sample);
    assert.deepEqual(measured, [sample.width, sample.height, 255]);
  }
  await page.evaluate(async (value) => {
    const { previewAttachment } = await import("/preview.js");
    await previewAttachment(document.querySelector("#preview"), "text.txt", new TextEncoder().encode(value), false, new AbortController().signal);
  }, fixture.text);
  assert.equal(await page.locator("#preview pre").textContent(), fixture.text);
  assert.deepEqual(external, []);
  console.log("Chromium rendered all three local image formats under restrictive CSP after URL revocation. No external requests.");
} finally {
  await browser?.close();
  await new Promise((resolve) => server.close(resolve));
}
