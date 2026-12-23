/** 📤️ Shared `sharp` side of the format tests: the banded image the Rust tests write under EXPORT_ROWS_ORACLE_OUTPUT. */
import {expect} from "bun:test";
import sharp from "sharp";

export const bandedDirectory=process.env.EXPORT_ROWS_ORACLE_OUTPUT;
export const bandedPixels=({width,height}:{width:number;height:number})=>Uint8Array.from({length:width*height*4},(_,i)=>(i*37+Math.floor(i/5))%256);
export async function decodeRgba(file:Uint8Array,width:number,height:number) {
  const {data,info}=await sharp(file,{failOn:"warning"}).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect([info.width,info.height,info.channels]).toEqual([width,height,4]);
  return [...data];
}
export const bandedFile=async(name:string)=>new Uint8Array(await Bun.file(`${bandedDirectory}/${name}`).arrayBuffer());
