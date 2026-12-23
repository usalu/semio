/** 🧪️ sharp decodes the neutral golden GIF to the dithered cube colours; run the Rust test with EXPORT_ROWS_ORACLE_OUTPUT first for the banded file. */
import {expect,test} from "bun:test";
import {bandedDirectory,bandedFile,bandedPixels,decodeRgba} from "../../../📤️export/🧪️tests/🟦️";
import fixture from "./🧫️fixtures/🔣️.json";

const bayer=[0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5];
/** 🎨️ The palette colour of each pixel, `null` where it is transparent. */
function quantised(pixels:ArrayLike<number>,width:number) {
  return Array.from({length:pixels.length/4},(_,i)=>{
    if(pixels[i*4+3]!<128)return null;
    const threshold=(bayer[(Math.floor(i/width)&3)*4+(i%width&3)]!+0.5)/16;
    return [6,7,6].map((levels,channel)=>Math.round(Math.floor(pixels[i*4+channel]!*(levels-1)/255+threshold)*255/(levels-1)));
  });
}
async function expectQuantised(file:Uint8Array,pixels:ArrayLike<number>,width:number,height:number) {
  const data=await decodeRgba(file,width,height);
  expect(Array.from({length:width*height},(_,i)=>data[i*4+3]===0?null:data.slice(i*4,i*4+3))).toEqual(quantised(pixels,width));
}

test("sharp decodes the golden GIF to the dithered cube colours",async()=>{
  const {width,height,pixels,fileHex}=fixture.golden;
  await expectQuantised(Buffer.from(fileHex,"hex"),pixels,width,height);
});
test.skipIf(!bandedDirectory)("sharp decodes the banded GIF to the dithered cube colours",async()=>{
  const {width,height}=fixture.banded;
  await expectQuantised(await bandedFile("image.gif"),bandedPixels(fixture.banded),width,height);
});
