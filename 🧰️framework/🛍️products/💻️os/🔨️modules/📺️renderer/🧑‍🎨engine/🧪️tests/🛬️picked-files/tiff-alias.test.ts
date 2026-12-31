// @vitest-environment node
import {expect,it} from "vitest";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
import sharp from "sharp";
import {createWgpuPageHostIo} from "../../🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts";
import {createWgpuPickedFiles} from "../../🎯️targets/🧊️wgpu/🛬️picked-files/🟦️.ts";
import rows from "./tiff-alias.json" with {type:"json"};
import schema from "./tiff-alias.schema.json" with {type:"json"};

it("imports actual TIFF and BMP drop bytes under the declared Raster type",async()=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);
 for(const row of rows){
  const original=await readFile(row.source),reference=row.expected==="image/tiff"?await sharp(original).raw().toBuffer({resolveWithObject:true}):undefined,files=createWgpuPickedFiles(),held=files.hold(new File([original],row.name,{type:row.declared}));
  const answer=JSON.parse(await createWgpuPageHostIo(files)(JSON.stringify({op:"import-held-file",token:held.token,readAs:"dataUrl",maxFileBytes:16*1024*1024,accept:"image/png,image/jpeg,image/gif,image/bmp,image/tiff,image/webp,application/json,.tif,.tiff"}),null));
  expect(answer[0].name).toBe(row.name);const [header,data]=answer[0].contents.split(",");expect(header).toBe(`data:${row.expected};base64`);expect(header.length+1).toBeLessThanOrEqual(37);
  const restored=Buffer.from(data,"base64");expect(restored).toEqual(original);
  if(reference){const decoded=await sharp(restored).raw().toBuffer({resolveWithObject:true});expect(decoded.info).toEqual(reference.info);expect(decoded.data).toEqual(reference.data);}
 }
});


it("does not relabel an unclaimed or unrecognized file",async()=>{
 const original=await readFile(rows[0]!.source),files=createWgpuPickedFiles(),io=createWgpuPageHostIo(files);
 const read=async(bytes:Uint8Array,accept:string)=>{const held=files.hold(new File([bytes],"candidate.tif",{type:"image/x-tiff"}));return JSON.parse(await io(JSON.stringify({op:"import-held-file",token:held.token,readAs:"dataUrl",maxFileBytes:4096,accept}),null))[0].contents as string;};
 expect((await read(original,"application/json")).startsWith("data:image/x-tiff;base64,")).toBe(true);
 expect((await read(original,"image/*")).startsWith("data:image/tiff;base64,")).toBe(true);
 const invalid=Uint8Array.from([0x49,0x49,0x2a,1,0,0]);expect((await read(invalid,"image/tiff")).startsWith("data:image/x-tiff;base64,")).toBe(true);
 await expect(sharp(invalid).metadata()).rejects.toThrow();
 const truncated=Uint8Array.from([0x49,0x49,0x2a,0]);expect((await read(truncated,"image/tiff")).startsWith("data:image/tiff;base64,")).toBe(true);
 await expect(sharp(truncated).metadata()).rejects.toThrow();
});


it("does not relabel BMP when the target does not accept it",async()=>{
 const row=rows.find(item=>item.expected==="image/bmp")!,original=await readFile(row.source),files=createWgpuPickedFiles(),io=createWgpuPageHostIo(files);
 const read=async(bytes:Uint8Array,accept:string)=>{const held=files.hold(new File([bytes],row.name,{type:row.declared}));return JSON.parse(await io(JSON.stringify({op:"import-held-file",token:held.token,readAs:"dataUrl",maxFileBytes:4096,accept}),null))[0].contents as string;};
 expect((await read(original,"image/tiff")).startsWith("data:image/x-ms-bmp;base64,")).toBe(true);
 expect((await read(original,"image/*")).startsWith("data:image/bmp;base64,")).toBe(true);
 expect((await read(Uint8Array.from([0x42,0x4e,0,0]),"image/bmp")).startsWith("data:image/x-ms-bmp;base64,")).toBe(true);
});
