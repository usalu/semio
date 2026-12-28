import assert from "node:assert/strict";
import type { Browser, Page } from "playwright";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";
import { parse } from "parse5";
import sharp from "sharp";
import { composite, readDownload } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import fixture from "./document-export-fixture.json" with { type: "json" };
import { emptyExample } from "./raster-release-browser.ts";

const timeout = 180_000;
export const expected = Buffer.alloc(fixture.width * fixture.height * 4);
for (let y = 0; y < fixture.height; y++) for (let x = 0; x < fixture.width; x++) {
  const source = ((y % fixture.tileHeight) * fixture.tileWidth + x % fixture.tileWidth) * 4;
  for (let channel = 0; channel < 4; channel++) expected[(y * fixture.width + x) * 4 + channel] = fixture.rgba[source + channel]!;
}

async function menu(page: Page, label: string) {
  await page.locator("[role=menubar] button").filter({ hasText: /^File$/ }).first().click();
  await page.locator("[role=menu] [role^=menuitem]").filter({ hasText: new RegExp("^\\d?" + label + "…?$") }).first().click({ timeout: 15_000 });
}

async function download(page: Page, label: string) {
  const pending = page.waitForEvent("download", { timeout });
  await menu(page, label);
  const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
  const staged = await Promise.race([pending.then(() => false), execute.waitFor({ timeout: 15_000 }).then(() => true)]);
  if (staged) await execute.click();
  const file = await pending;
  return { name: file.suggestedFilename(), bytes: await readDownload(file) };
}

/** 🖼️ Independently checks that an SVG contains an image and renders the fixture exactly. */
export async function checkSvg(bytes: Buffer): Promise<void> {
  const document = parse(bytes.toString("utf8"));
  const nodes: any[] = [document];
  let svg = 0, image = 0;
  while (nodes.length) {
    const node = nodes.pop();
    if (node.tagName === "svg") svg++;
    if (node.tagName === "image") image++;
    nodes.push(...(node.childNodes ?? []));
  }
  assert.equal(svg, 1, "SVG root is required");
  assert.ok(image >= 1, "The composite must be embedded as an image");
  const decoded = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.equal(decoded.info.width, fixture.width);
  assert.equal(decoded.info.height, fixture.height);
  assert.equal(decoded.info.channels, 4);
  assert.ok(decoded.data.equals(expected), "SVG must render the fixture pixels");
}

/** 📕️ Independently checks the PDF page, image XObject and its decoded pixels. */
export async function checkPdf(bytes: Buffer): Promise<void> {
  const task = getDocument({ data: new Uint8Array(bytes), useSystemFonts: true });
  try {
    const document = await task.promise;
    assert.equal(document.numPages, 1);
    const page = await document.getPage(1);
    assert.deepEqual(page.view, [0, 0, fixture.width, fixture.height]);
    const ops = await page.getOperatorList();
    assert.ok(ops.fnArray.some((op, index) => op === OPS.transform && JSON.stringify(ops.argsArray[index]) === JSON.stringify([fixture.width, 0, 0, fixture.height, 0, 0])), "The composite must cover the page at one point per pixel");
    const images = ops.fnArray.flatMap((op, index) => op === OPS.paintImageXObject ? [ops.argsArray[index]![0] as string] : []);
    assert.equal(images.length, 1, "The page must paint one composite image");
    const image: any = await new Promise(resolve => page.objs.get(images[0]!, resolve));
    assert.equal(image.width, fixture.width);
    assert.equal(image.height, fixture.height);
    const pixels = Buffer.from(image.data);
    assert.ok(pixels.length === expected.length || pixels.length === fixture.width * fixture.height * 3);
    const channels = pixels.length / (fixture.width * fixture.height);
    const actual = Buffer.alloc(expected.length);
    for (let i = 0; i < fixture.width * fixture.height; i++) {
      actual[i * 4] = pixels[i * channels]!;
      actual[i * 4 + 1] = pixels[i * channels + 1]!;
      actual[i * 4 + 2] = pixels[i * channels + 2]!;
      actual[i * 4 + 3] = channels === 4 ? pixels[i * channels + 3]! : 255;
    }
    assert.ok(actual.equals(expected), "PDF image pixels must reproduce the fixture");
  } finally { await task.destroy(); }
}

/** 📄️ Exercises the actual Raster File menu downloads in a clean browser context. */
export async function verifyRasterDocumentExports(browser: Browser, origin: string): Promise<void> {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  const errors: string[] = [];
  try {
    const page = await context.newPage();
    page.on("pageerror", error => errors.push(error.message));
    const response = await page.goto(origin, { waitUntil: "commit", timeout });
    assert.ok(response?.ok());
    await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { timeout });
    assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
    await dismissIntroduction(page);
    await page.locator(composite).first().locator("canvas").first().waitFor({ state: "visible", timeout });
    await emptyExample(page);
    const png = await sharp(expected, { raw: { width: fixture.width, height: fixture.height, channels: 4 } }).png().toBuffer();
    const picker = page.waitForEvent("filechooser", { timeout });
    await menu(page, "Import Image");
    await (await picker).setFiles({ name: "document-fixture.png", mimeType: "image/png", buffer: png });
    await page.waitForFunction(selector => {
      const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { name: string; imageKey?: string }[];
      return layers.some(row => row.name === "Imported Image" && row.imageKey);
    }, composite, { timeout });
    const svg = await download(page, "Export SVG");
    assert.match(svg.name, /\.svg$/i);
    await checkSvg(svg.bytes);
    const pdf = await download(page, "Export PDF");
    assert.match(pdf.name, /\.pdf$/i);
    await checkPdf(pdf.bytes);
    assert.deepEqual(errors, []);
  } finally { await context.close().catch(() => undefined); }
}
