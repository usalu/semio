/** 🖼️ Verifies that Draw's owned SVG download embeds the canonical imported image without a screen-resolution conversion. */
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import sharp from "sharp";
import { openCommandForm } from "./command-panel-28.mjs";

const PNG_URI = "data:image/png;base64,";

function canonicalBytes(encoded, description) {
  assert(typeof encoded === "string" && encoded.length > 0, `${description} is empty`);
  const bytes = Buffer.from(encoded, "base64");
  assert.equal(bytes.toString("base64"), encoded, `${description} is not canonical base64`);
  return bytes;
}

export async function inspectDrawSvgImage(hrefs, expected, original) {
  assert.equal(hrefs.length, 1, "the one-image drawing must export exactly one embedded image");
  const href = hrefs[0];
  assert(href?.startsWith(PNG_URI), "the SVG must embed its PNG image");
  const bytes = canonicalBytes(href.slice(PNG_URI.length), "the SVG image data URI");
  const { data, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([info.width, info.height, info.channels], [expected.width, expected.height, 4], "SVG embedded image extent differs from the original");
  for (let source = 0, embedded = 0; source < expected.pixels.length; source += 3, embedded += 4) {
    if (expected.pixels[source] !== data[embedded] || expected.pixels[source + 1] !== data[embedded + 1] ||
        expected.pixels[source + 2] !== data[embedded + 2] || data[embedded + 3] !== 255) {
      assert.fail(`SVG embedded image pixel ${source / 3} differs from the original`);
    }
  }
  assert(bytes.equals(original), "SVG embedded image bytes differ from the saved Draw asset");
  return { width: info.width, height: info.height, bytes: bytes.length };
}

async function downloadDrawFile(page, format) {
  const form = await openCommandForm(page, "exportDocument");
  await form.arg("format").click();
  await page.getByRole("option", { name: format, exact: true }).click();
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 60000 }),
    form.execute.click(),
  ]);
  assert.equal(await download.failure(), null, `Draw failed to download its ${format}`);
  return readFile(await download.path(), "utf8");
}

export async function assertDrawSvgImageExport(page, expected, destination) {
  const saved = JSON.parse(await downloadDrawFile(page, "JSON"));
  const images = saved.layers.filter(layer => layer.kind === "image");
  assert.equal(images.length, 1, "the saved Draw document must contain the imported image");
  const asset = saved.assets[images[0].imageKey];
  assert.equal(asset?.mediaType, "image/png", "the saved asset must be the imported PNG");
  assert.equal(asset.source.kind, "inline", "the saved Draw asset must carry its canonical source bytes");
  const original = canonicalBytes(asset.source.data, "the saved Draw asset");

  const svg = await downloadDrawFile(page, "SVG");
  const hrefs = await page.evaluate(source => {
    const namespace = "http://www.w3.org/2000/svg";
    const document = new DOMParser().parseFromString(source, "image/svg+xml");
    if (document.documentElement.namespaceURI !== namespace || document.documentElement.localName !== "svg" || document.getElementsByTagName("parsererror").length) {
      throw new Error("Draw downloaded invalid SVG XML");
    }
    return Array.from(document.getElementsByTagNameNS(namespace, "image"), image =>
      image.getAttribute("href") ?? image.getAttributeNS("http://www.w3.org/1999/xlink", "href"));
  }, svg);
  const proof = await inspectDrawSvgImage(hrefs, expected, original);
  await writeFile(destination, svg, "utf8");
  return proof;
}
