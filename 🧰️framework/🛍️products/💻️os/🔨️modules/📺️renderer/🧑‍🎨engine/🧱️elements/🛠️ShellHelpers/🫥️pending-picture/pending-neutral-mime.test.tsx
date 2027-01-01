import * as React from "react";
import { render, cleanup, act } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { Blob, File } from "node:buffer";
import sharp from "sharp";
import Ajv from "ajv";
import neutralSchema from "./🧪️tests/neutral-mime.schema.json";
import neutralMime from "./🧪️tests/neutral-mime.json";
import sizing from "./🧪️tests/bitmap-sizing.json";
import { decodePendingPictureV1 } from "./🟦️.ts";
import { showPendingImportV1, usePendingPicturesV1 } from "./🟦️.tsx";
afterEach(()=>{cleanup();vi.unstubAllGlobals();});
function install(){
 const closes: ReturnType<typeof vi.fn>[]=[], decoded: {file:Blob}[]=[];
 vi.stubGlobal("Blob",Blob);
 vi.stubGlobal("createImageBitmap",vi.fn(async(file:Blob,options?:ImageBitmapOptions)=>{
  const image=sharp(new Uint8Array(await file.arrayBuffer()));
  if (options?.imageOrientation === "from-image") image.autoOrient();
  if (options?.resizeWidth !== undefined || options?.resizeHeight !== undefined) image.resize({width:options.resizeWidth,height:options.resizeHeight});
  const {data,info}=await image.ensureAlpha().raw().toBuffer({resolveWithObject:true});
  const close=vi.fn();closes.push(close);decoded.push({file});return {width:info.width,height:info.height,data,close};
 }));
 return {closes,decoded};
}

test("neutral MIME cases obey the shared schema",()=>{expect(new Ajv().validate(neutralSchema,neutralMime)).toBe(true);});
for(const row of neutralMime) test(`neutral ${row.format} MIME ${row.input || "empty"} decodes a bounded stand-in`,async()=>{
 const raw=sharp({create:{width:8,height:4,channels:4,background:"#d06432"}});
 const source=await (row.format === "png" ? raw.png() : raw.jpeg()).toBuffer(),port=install();
 const result=await decodePendingPictureV1(new File([source],`picture.${row.format}`,{type:row.input}),()=>true);
 expect(result).toBeDefined();expect([result!.width,result!.height]).toEqual([8,4]);
 expect(port.decoded[0].file.type).toBe(row.expected);result!.image.close();expect(port.closes[0]).toHaveBeenCalledOnce();
});

test("mounts an empty-MIME PNG stand-in in its owning document",async()=>{
 const source=await sharp({create:{width:8,height:4,channels:4,background:"#d06432"}}).png().toBuffer(),port=install(),shell={},owner={plugin:"draw",app:"draw",instance:1,window:"canvas"};
 function Probe(){const pictures=usePendingPicturesV1({shell,owner},"document");return React.createElement("output",{"data-testid":"preview"},pictures.map(p=>p.image?`${p.width}x${p.height}`:"loading").join(","));}
 const view=render(React.createElement(Probe));let entry!:ReturnType<typeof showPendingImportV1>;act(()=>{entry=showPendingImportV1({shell,owner,name:"photo.png",file:new File([source],"photo.png",{type:""}) as unknown as globalThis.File,current:()=>true,cancel:()=>{}})});
 await vi.waitFor(()=>expect(view.getByTestId("preview").textContent).toBe("8x4"));act(()=>entry.drop());expect(port.closes.every(close=>close.mock.calls.length===1)).toBe(true);cleanup();
});

test("refuses an unrecognized or truncated neutral header before bitmap decode",async()=>{
 install();
 for(const source of [new Uint8Array([0,1,2,3]),new Uint8Array([137,80,78,71,13,10,26,10])]){
  expect(await decodePendingPictureV1(new File([source],"picture.png",{type:""}),()=>true)).toBeUndefined();
 }
 expect(createImageBitmap).not.toHaveBeenCalled();
});

test("keeps generic-MIME WebP decoding",async()=>{
 const source=await sharp({create:{width:8,height:4,channels:4,background:"#d06432"}}).webp({lossless:true}).toBuffer(),port=install();
 const result=await decodePendingPictureV1(new File([source],"picture.webp",{type:"application/octet-stream"}),()=>true);
 expect(result).toBeDefined();expect(port.decoded[0].file.type).toBe("image/webp");result!.image.close();expect(port.closes[0]).toHaveBeenCalledOnce();
});

test.each(sizing.cases)("scales $format in its displayed axes using the encoded orientation", async (row) => {
 const photo=sharp({create:{width:row.width,height:row.height,channels:3,background:"#d06432"}}).withMetadata({orientation:row.orientation});
 const source=await (row.format === "jpeg" ? photo.jpeg() : photo.png()).toBuffer();
 const oracle=await sharp(source).autoOrient().toBuffer({resolveWithObject:true});
 expect([oracle.info.width,oracle.info.height]).toEqual(row.upright);
 install();
 const result=await decodePendingPictureV1(new File([source],"picture",{type:"application/octet-stream"}),()=>true);
 expect([result?.width,result?.height]).toEqual(row.upright);
 expect([result?.image.width,result?.image.height]).toEqual(row.preview);
 result?.image.close();
});
