import * as React from "react";
import { render, cleanup, act } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { Blob, File } from "node:buffer";
import sharp from "sharp";
import fixture from "./🧪️tests/webp.json";
import metadataScan from "./🧪️tests/webp-metadata-io.json";
import { decodePendingPictureV1 } from "./🟦️.ts";
import { showPendingImportV1, PendingPictureV1, usePendingPicturesV1 } from "./🟦️.tsx";

afterEach(() => vi.unstubAllGlobals());
const pixels = Uint8Array.from({ length: fixture.width * fixture.height * 4 }, (_, i) => i % 4 === 3 ? 255 : (i * 17 + Math.floor(i / 4)) % 256);
const make = async (orientation: number) => new Uint8Array(await sharp(pixels, { raw: { width: fixture.width, height: fixture.height, channels: 4 } }).withMetadata({ orientation }).webp({ lossless: true }).toBuffer());

function install(onTransfer: () => void = () => {}) {
 const closes: ReturnType<typeof vi.fn>[] = [], decoded: any[] = [], canvases: any[] = [];
 vi.stubGlobal("Blob", Blob);
 vi.stubGlobal("createImageBitmap", vi.fn(async (file: Blob, options: ImageBitmapOptions) => {
  const {data,info}=await sharp(new Uint8Array(await file.arrayBuffer())).resize({width: options.resizeWidth}).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  const close=vi.fn();closes.push(close);const image={width:info.width,height:info.height,data:new Uint8Array(data),close};decoded.push({file,options,image});return image;
 }));
 vi.stubGlobal("OffscreenCanvas", class {
  width:number;height:number;data:Uint8Array;matrix=[1,0,0,1,0,0];close=vi.fn();
  constructor(width:number,height:number){this.width=width;this.height=height;this.data=new Uint8Array(width*height*4);canvases.push(this)}
  getContext(){return {save:()=>{},restore:()=>{this.matrix=[1,0,0,1,0,0]},transform:(...v:number[])=>{this.matrix=v},drawImage:(image:any)=>{const [a,b,c,d,e,f]=this.matrix;for(let y=0;y<image.height;y++)for(let x=0;x<image.width;x++){const dx=Math.floor(a!*(x+.5)+c!*(y+.5)+e!),dy=Math.floor(b!*(x+.5)+d!*(y+.5)+f!);this.data.set(image.data.subarray((y*image.width+x)*4,(y*image.width+x+1)*4),(dy*this.width+dx)*4)}}}}
  transferToImageBitmap(){const close=vi.fn();closes.push(close);const image={width:this.width,height:this.height,data:this.data.slice(),close};onTransfer();return image}
 });
 return {closes,decoded,canvases};
}

for (const orientation of fixture.orientations) test(`WebP orientation ${orientation} equals the sharp pixel oracle`,async()=>{
 const source=await make(orientation),port=install(),file=new File([source],"picture",{type:orientation===6?fixture.genericMime:"image/webp"}),result=await decodePendingPictureV1(file,()=>true);
 const expected=await sharp(source).rotate().ensureAlpha().raw().toBuffer({resolveWithObject:true});
 expect(result).toBeDefined();expect([result!.width,result!.height]).toEqual([expected.info.width,expected.info.height]);
 expect([...((result!.image as any).data)]).toEqual([...expected.data]);
 expect(port.decoded[0].options.imageOrientation).toBe("none");expect(port.decoded[0].options.resizeWidth).toBeLessThanOrEqual(1024);expect(port.canvases.length).toBe(orientation===1?0:1);
 result!.image.close();expect(port.closes.every(close=>close.mock.calls.length===1)).toBe(true);
});

test("retiring a mounted WebP while it decodes closes its bitmap",async()=>{
 const source=await make(6),gate=Promise.withResolvers<ImageBitmap>(),close=vi.fn(),shell={},owner={plugin:"raster",app:"raster",instance:1,window:"canvas"};
 vi.stubGlobal("Blob",Blob);vi.stubGlobal("createImageBitmap",vi.fn(()=>gate.promise));
 const entry=showPendingImportV1({shell,owner,name:"picture.webp",file:new File([source],"picture.webp",{type:"image/webp"}) as unknown as globalThis.File,current:()=>true,cancel:()=>{}});
 const view=render(React.createElement(PendingPictureV1,{shell,owner,locale:"en"}));expect(view.container.querySelector("[data-paint2d-pending-import]")).not.toBeNull();
 await vi.waitFor(()=>expect(createImageBitmap).toHaveBeenCalledOnce());entry.drop();gate.resolve({width:7,height:3,close} as unknown as ImageBitmap);await gate.promise;await vi.waitFor(()=>expect(close).toHaveBeenCalledOnce());
 cleanup();
});


test("retirement after orientation closes both bitmaps and clears the canvas",async()=>{
 const source=await make(6);let current=true;const port=install(()=>{current=false});
 expect(await decodePendingPictureV1(new File([source],"picture.webp",{type:"image/webp"}),()=>current)).toBeUndefined();
 expect(port.closes).toHaveLength(2);expect(port.closes.every(close=>close.mock.calls.length===1)).toBe(true);expect([port.canvases[0].width,port.canvases[0].height]).toEqual([0,0]);
});

test.each([[2048,1024,1024],[1024,2048,512]])("bounds WebP %i by %i during browser decode",async(width,height,expectedWidth)=>{
 const source=await sharp({create:{width,height,channels:4,background:"#d0643280"}}).withMetadata({orientation:6}).webp({lossless:true}).toBuffer();
 const bitmap={width:expectedWidth,height:Math.round(expectedWidth*height/width),close:vi.fn()},oriented={close:vi.fn()},canvas=vi.fn(function(this:any,w:number,h:number){this.width=w;this.height=h;this.getContext=()=>({save:vi.fn(),restore:vi.fn(),transform:vi.fn(),drawImage:vi.fn()});this.transferToImageBitmap=()=>oriented;});
 vi.stubGlobal("Blob",Blob);vi.stubGlobal("createImageBitmap",vi.fn(async()=>bitmap));vi.stubGlobal("OffscreenCanvas",canvas);
 const result=await decodePendingPictureV1(new File([source],"large.webp",{type:"image/webp"}),()=>true);
 expect(createImageBitmap).toHaveBeenCalledWith(expect.anything(),{resizeWidth:expectedWidth,resizeHeight:bitmap.height,resizeQuality:"medium",imageOrientation:"none"});expect(canvas).toHaveBeenCalledWith(bitmap.height,bitmap.width);expect(Math.max(bitmap.width,bitmap.height)).toBeLessThanOrEqual(1024);expect([result?.width,result?.height]).toEqual([height,width]);expect(bitmap.close).toHaveBeenCalledOnce();result!.image.close();expect(oriented.close).toHaveBeenCalledOnce();
});

test("rejects an oversized decoded WebP bitmap before allocating its orientation canvas",async()=>{
 const source=await make(6),bitmap={width:2048,height:1024,close:vi.fn()},canvas=vi.fn();vi.stubGlobal("Blob",Blob);vi.stubGlobal("createImageBitmap",vi.fn(async()=>bitmap));vi.stubGlobal("OffscreenCanvas",canvas);
 expect(await decodePendingPictureV1(new File([source],"x.webp",{type:"image/webp"}),()=>true)).toBeUndefined();expect(bitmap.close).toHaveBeenCalledOnce();expect(canvas).not.toHaveBeenCalled();
});


test("mounts the upright WebP thumbnail in the exact document window",async()=>{
 const source=await make(6),port=install(),shell={},owner={plugin:"raster",app:"raster",instance:1,window:"canvas"};
 function Probe(){const pictures=usePendingPicturesV1({shell,owner},"document");return React.createElement("output",{ "data-testid":"preview" },pictures.map(p=>p.image?`${p.width}x${p.height}`:"loading").join(","));}
 const view=render(React.createElement(Probe));let entry!:ReturnType<typeof showPendingImportV1>;act(()=>{entry=showPendingImportV1({shell,owner,name:"photo.webp",file:new File([source],"photo.webp",{type:"image/webp"}) as unknown as globalThis.File,current:()=>true,cancel:()=>{}})});
 await vi.waitFor(()=>expect(view.getByTestId("preview").textContent).toBe("3x7"));act(()=>entry.drop());expect(port.closes.every(close=>close.mock.calls.length===1)).toBe(true);cleanup();
});


async function metadataWithJunk(chunks: number) {
  const raw = Buffer.from(await make(metadataScan.orientation));
  let exif = 12;
  while (exif + 8 <= raw.length && raw.toString("ascii", exif, exif + 4) !== "EXIF") {
    const length = raw.readUInt32LE(exif + 4);
    exif += 8 + length + (length & 1);
  }
  expect(raw.toString("ascii", exif, exif + 4)).toBe("EXIF");
  const padding = Buffer.alloc(chunks * 8);
  for (let at = 0; at < padding.length; at += 8) padding.write("JUNK", at, "ascii");
  const combined = Buffer.concat([raw.subarray(0, exif), padding, raw.subarray(exif)]);
  combined.writeUInt32LE(combined.length - 8, 4);
  return new File([new Uint8Array(combined)], "metadata.webp", { type: "image/webp" });
}

test("batches WebP chunk reads and keeps the independently decoded orientation", async () => {
  const file = await metadataWithJunk(metadataScan.shortRunChunks);
  const bytes = new Uint8Array(await file.arrayBuffer());
  const expected = await sharp(bytes).autoOrient().metadata();
  const slices = Blob.prototype.slice.bind(file);
  const reads: [number, number][] = [];
  vi.spyOn(file, "slice").mockImplementation((start, end, type) => {
    const chunk = slices(start, end, type);
    const buffer = chunk.arrayBuffer.bind(chunk);
    chunk.arrayBuffer = () => { reads.push([start ?? 0, end ?? file.size]); return buffer(); };
    return chunk;
  });
  install();
  const preview = await decodePendingPictureV1(file, () => true);
  expect([preview?.width, preview?.height]).toEqual([expected.autoOrient.width, expected.autoOrient.height]);
  expect(reads[0]).toEqual([0, metadataScan.prefixBytes]);
  expect(reads.length).toBeLessThan(12);
  for (const [start, end] of reads) expect((end ?? file.size) - (start ?? 0)).toBeLessThanOrEqual(metadataScan.pageBytes);
  preview?.image.close();
});

test("retires the WebP metadata scan after its in-flight read", async () => {
  const file = await metadataWithJunk(metadataScan.shortRunChunks);
  const read = Blob.prototype.slice.bind(file);
  let current = true, reads = 0;
  const slice = vi.spyOn(file, "slice").mockImplementation((start, end, type) => {
    const chunk = read(start, end, type);
    if (++reads === 2) {
      const buffer = chunk.arrayBuffer.bind(chunk);
      chunk.arrayBuffer = async () => {
        const bytes = await buffer();
        current = false;
        return bytes;
      };
    }
    return chunk;
  });
  const decode = vi.fn();
  vi.stubGlobal("createImageBitmap", decode);
  expect(await decodePendingPictureV1(file, () => current)).toBeUndefined();
  expect(slice).toHaveBeenCalledTimes(2);
  expect(decode).not.toHaveBeenCalled();
});

test("declines the optional WebP preview at the scan budget", async () => {
  const file = await metadataWithJunk(metadataScan.oversizedRunChunks);
  const slice = vi.spyOn(file, "slice");
  const decode = vi.fn(async () => ({ width: metadataScan.ordinaryWidth, height: metadataScan.ordinaryHeight, close() {} }));
  vi.stubGlobal("createImageBitmap", decode);
  expect(await decodePendingPictureV1(file, () => true)).toBeUndefined();
  expect(slice).toHaveBeenCalledTimes(metadataScan.allowedReads + 1);
  expect(decode).not.toHaveBeenCalled();
}, 20000);
