import { describe, expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import sharp from "sharp";
import { verifyRasterScaledExportsV1 } from "./raster-scaled-export-gate.ts";
import fixture from "./raster-scaled-export-fixture.json";
import schema from "./raster-scaled-export-fixture.schema.json";
import { sourcePixels, verifyScaledExport } from "./raster-scaled-export-oracle.ts";

describe("scaled export fixture and oracle", () => {
  test("exports the opt-in packed gate without launching a browser", () => {
    expect(typeof verifyRasterScaledExportsV1).toBe("function");
  });
  test("validates neutral geometry and alpha", () => {
    expect(new Ajv2020().validate(schema, fixture)).toBe(true);
    expect(fixture.output).toEqual(fixture.document.map(value => value * fixture.percent / 100));
    expect(fixture.width).toBe(fixture.output[0]);
    expect(new Set(fixture.quadrants.map(pixel => pixel[3])).size).toBe(3);
  });
  test("accepts real independently encoded scaled PNG and JPEG and rejects wrong output", async () => {
    const [sw, sh] = fixture.source, [dw, dh] = fixture.document;
    const source = await sharp(sourcePixels(), {raw:{width:sw!, height:sh!, channels:4}}).png().toBuffer();
    const canvas = await sharp({create:{width:dw!, height:dh!, channels:4, background:{r:0,g:0,b:0,alpha:0}}}).composite([{input:source,left:(dw!-sw!)/2,top:(dh!-sh!)/2}]).png().toBuffer();
    const resized = await sharp(canvas).resize(fixture.output[0], fixture.output[1], {kernel:"nearest"}).png().toBuffer();
    const jpeg = await sharp(resized).flatten({background:{r:32,g:64,b:96}}).jpeg({quality:fixture.quality}).toBuffer();
    await verifyScaledExport(resized, "png");
    await verifyScaledExport(jpeg, "jpeg");
    await expect(verifyScaledExport(canvas, "png")).rejects.toThrow();
    const opaque = await sharp(resized).flatten({background:"#ffffff"}).png().toBuffer();
    await expect(verifyScaledExport(opaque, "png")).rejects.toThrow();
    const wrongBackground = await sharp(resized).flatten({background:"#ffffff"}).jpeg({quality:100}).toBuffer();
    await expect(verifyScaledExport(wrongBackground, "jpeg")).rejects.toThrow();
    const blank = await sharp({create:{width:256,height:256,channels:3,background:{r:32,g:64,b:96}}}).jpeg().toBuffer();
    await expect(verifyScaledExport(blank, "jpeg")).rejects.toThrow();
  });
});
