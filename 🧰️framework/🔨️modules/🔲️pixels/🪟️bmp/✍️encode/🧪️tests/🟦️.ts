/** 🧪️ No library in the workspace reads BMP, so this reads the golden file by the published BITMAPV4HEADER layout and lets sharp confirm the recovered image; run the Rust test with EXPORT_ROWS_ORACLE_OUTPUT first for the banded file. */
import {expect,test} from "bun:test";
import sharp from "sharp";
import {bandedDirectory,bandedFile,bandedPixels,decodeRgba} from "../../../📤️export/🧪️tests/🟦️";
import fixture from "./🧫️fixtures/🔣️.json";

function readBmp(file:Uint8Array) {
  const view=new DataView(file.buffer,file.byteOffset,file.byteLength),u32=(at:number)=>view.getUint32(at,true);
  expect([file[0],file[1],u32(2),u32(14),view.getUint16(26,true),view.getUint16(28,true),u32(30)]).toEqual([0x42,0x4d,file.length,108,1,32,3]);
  const width=view.getInt32(18,true),height=-view.getInt32(22,true),shifts=[54,58,62,66].map(at=>Math.log2((u32(at)&-u32(at))>>>0));
  const data=new Uint8Array(width*height*4);
  for(let i=0;i<width*height;i++){const value=u32(u32(10)+i*4);shifts.forEach((shift,channel)=>{data[i*4+channel]=value>>>shift&255;});}
  return {width,height,data};
}
async function expectBmp(file:Uint8Array,pixels:ArrayLike<number>,width:number,height:number) {
  const image=readBmp(file);
  expect([image.width,image.height]).toEqual([width,height]);
  const png=await sharp(image.data,{raw:{width,height,channels:4}}).png().toBuffer();
  expect(await decodeRgba(png,width,height)).toEqual(Array.from(pixels));
}

test("the golden BMP file holds the source pixels",async()=>{
  const {width,height,pixels,fileHex}=fixture.golden;
  await expectBmp(Buffer.from(fileHex,"hex"),pixels,width,height);
});
test.skipIf(!bandedDirectory)("the banded BMP file holds the source pixels",async()=>{
  const {width,height}=fixture.banded;
  await expectBmp(await bandedFile("image.bmp"),bandedPixels(fixture.banded),width,height);
});
