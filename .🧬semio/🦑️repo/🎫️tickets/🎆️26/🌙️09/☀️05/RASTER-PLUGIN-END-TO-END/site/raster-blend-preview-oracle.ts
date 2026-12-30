import assert from "node:assert/strict";
import sharp from "sharp";
import fixture from "./raster-blend-preview.fixture.json";

/** 🧮️ Checks the authored opaque blend values against independent libvips compositing. */
export async function blendPreviewOracleV1():Promise<void>{
 for(const row of fixture.modes){
  const blend=row.id==="normal"?"over":row.id as "multiply"|"screen";
  const actual=await sharp(Buffer.from(fixture.lower),{raw:{width:1,height:1,channels:4}}).composite([{input:Buffer.from(fixture.upper),raw:{width:1,height:1,channels:4},blend}]).raw().toBuffer();
  row.rgba.forEach((value,i)=>assert.ok(Math.abs(value-actual[i]!)<=fixture.oracleTolerance,row.id+" oracle channel "+i));
 }
}
