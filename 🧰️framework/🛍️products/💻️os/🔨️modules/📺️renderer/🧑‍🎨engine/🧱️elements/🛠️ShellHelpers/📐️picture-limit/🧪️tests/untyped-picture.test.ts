import { Blob, File } from "node:buffer";
/** 🖼️ Byte-identified pictures get a bounded resize offer without reliable MIME metadata. */
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import sharp from "sharp";
import { oversizedPictureV1 } from "../🟦️.ts";
import fixture from "./📄️untyped-picture.json";
beforeEach(() => { vi.stubGlobal("Blob", Blob); vi.stubGlobal("File", File); });
afterEach(() => vi.unstubAllGlobals());

for (const row of fixture.cases) test(`${row.format} with ${row.declared || "empty"} MIME`, async () => {
  const encoded = await sharp({create:{width:fixture.width,height:fixture.height,channels:3,background:"#406080"}}).toFormat(row.format as "png"|"jpeg"|"webp").toBuffer();
  const original = new File([new Uint8Array(encoded)], `picture.${row.format === "jpeg" ? "jpg" : row.format}`, {type:row.declared});
  const metadata = await sharp(encoded).metadata(); expect(metadata.format).toBe(row.format);
  const close=vi.fn(), codec=vi.fn(async (blob:Blob) => {
    const bytes=Buffer.from(await blob.arrayBuffer()), info=await sharp(bytes).metadata();
    expect(blob.type).toBe(`image/${row.format}`);
    return {width:info.width!,height:info.height!,opaque:true,close,encode:async(width:number,height:number,type:"image/png"|"image/jpeg")=>new Uint8Array(await sharp(bytes).resize(width,height).toFormat(type==="image/jpeg"?"jpeg":"png").toBuffer())};
  });
  const offer=await oversizedPictureV1(original,fixture,codec); expect(offer?.file).toBe(original); expect(offer?.width).toBe(fixture.width); expect(offer?.height).toBe(fixture.height);
  const result=await offer!.scaled(new AbortController().signal); expect(result?.type).toBe(row.output);
  expect(result?.name.endsWith(row.output==="image/jpeg"?".jpg":".png")).toBe(true);
  const output=await sharp(Buffer.from(await result!.arrayBuffer())).metadata();
  expect(output.format).toBe(row.output==="image/jpeg"?"jpeg":"png"); expect(output.width!*output.height!).toBeLessThanOrEqual(fixture.maximumPixels);
  expect(close).toHaveBeenCalledTimes(2);
  const cancelled = new AbortController(); cancelled.abort();
  await expect(offer!.scaled(cancelled.signal)).rejects.toMatchObject({name:"AbortError"});
  expect(codec).toHaveBeenCalledTimes(2);
});
test("unrecognized bytes retain the command fallback", async () => {
  const codec=vi.fn(async()=>{throw new Error("invalid picture");});
  expect(await oversizedPictureV1(new File(["not an image"],"file.dat",{type:"application/octet-stream"}),fixture,codec)).toBeUndefined();
  expect(codec).not.toHaveBeenCalled();
  expect(await oversizedPictureV1(new File(["not an image"],"file.png",{type:"image/png"}),fixture,codec)).toBeUndefined();
});

for (const format of ["png","jpeg","webp"] as const) test(`small ${format} with generic MIME uses bounded header`, async () => {
  const encoded = await sharp({create:{width:10,height:10,channels:3,background:"#406080"}}).toFormat(format).toBuffer();
  const codec=vi.fn(async()=>{throw new Error("unexpected decode");});
  expect(await oversizedPictureV1(new File([new Uint8Array(encoded)],"photo",{type:"application/octet-stream"}),fixture,codec)).toBeUndefined();
  expect(codec).not.toHaveBeenCalled();
});
