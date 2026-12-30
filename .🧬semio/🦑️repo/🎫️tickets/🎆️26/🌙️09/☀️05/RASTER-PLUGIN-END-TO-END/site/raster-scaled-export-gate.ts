import assert from "node:assert/strict";
import type { Browser, Page } from "playwright";
import sharp from "sharp";
import { composite, readDownload } from "../🔬️raster-check-driver.ts";
import { boot, choose, menu } from "./raster-archive-gate.ts";
import { emptyExample } from "./raster-release-browser.ts";
import fixture from "./raster-scaled-export-fixture.json";
import { sourcePixels, verifyScaledExport } from "./raster-scaled-export-oracle.ts";

const timeout = 180_000;

async function exportScaled(page: Page, format: "PNG" | "JPEG") {
  const pending = page.waitForEvent("download", {timeout});
  await menu(page, "File", "Export " + format);
  const scale = page.getByLabel(format === "PNG" ? "Scale (%)" : "Width (pixels)", {exact:true}).filter({visible:true}).first();
  await scale.fill(String(format === "PNG" ? fixture.percent : fixture.width));
  await scale.blur();
  if (format === "JPEG") {
    const quality = page.getByLabel("Quality", {exact:true}).filter({visible:true}).first();
    await quality.fill(String(fixture.quality));
    await quality.blur();
    const background = page.getByLabel("Background Colour (#rrggbb)", {exact:true}).filter({visible:true}).first();
    await background.fill("#" + fixture.background.map(value => value.toString(16).padStart(2,"0")).join(""));
    await background.blur();
  }
  const edges = page.getByRole("button", {name:"Keep hard pixel edges", exact:true}).filter({visible:true}).first();
  if (await edges.getAttribute("aria-pressed") !== "true") await edges.click();
  await page.getByRole("button", {name:"Execute", exact:true}).filter({visible:true}).first().click();
  const file = await pending;
  const result = {name:file.suggestedFilename(), bytes:await readDownload(file)};
  const panel = page.getByRole("button", {name:"Command", exact:true}).filter({visible:true}).first();
  if (await panel.count() && await panel.getAttribute("aria-pressed") === "true") await panel.click();
  return result;
}

/** 🖼️ Exercises staged PNG percentage and JPEG width exports from the packed app. */
export async function verifyRasterScaledExportsV1(browser: Browser, origin: string): Promise<void> {
  const context = await browser.newContext({locale:"en-US", viewport:{width:1600,height:1050}, acceptDownloads:true});
  const errors: string[] = [];
  try {
    const page = await context.newPage();
    page.on("pageerror", error => errors.push(error.message));
    await boot(page, origin);
    await emptyExample(page);
    const [width,height] = fixture.source as [number,number];
    const input = await sharp(sourcePixels(), {raw:{width,height,channels:4}}).png().toBuffer();
    await choose(page, "Import Image", {name:"scaled-fixture.png", mimeType:"image/png", buffer:input});
    await page.waitForFunction(selector => {
      const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as {name:string; imageKey?:string}[];
      return layers.some(row => row.name === "Imported Image" && row.imageKey);
    }, composite, {timeout});
    const png = await exportScaled(page, "PNG");
    assert.match(png.name, /\.png$/i);
    await verifyScaledExport(png.bytes, "png");
    const jpeg = await exportScaled(page, "JPEG");
    assert.match(jpeg.name, /\.jpe?g$/i);
    await verifyScaledExport(jpeg.bytes, "jpeg");
    assert.deepEqual(errors, []);
  } finally {
    await context.close().catch(() => undefined);
  }
}
