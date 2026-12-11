/** 🧪️ Sharp decoding checks opaque target, nonmatching and transparent pixels. */
import {test,expect} from "bun:test";
import sharp from "sharp";
import {countPixels} from "./appearance-pixels.mjs";
import fixture from "./appearance-folder.json" with {type:"json"};
test("independent pixel matcher distinguishes target, replacement and transparent pixels",async()=>{
 const rgba=Buffer.from([...fixture.rgb,255,255,0,0,255,...fixture.rgb,0]);
 const png=await sharp(rgba,{raw:{width:3,height:1,channels:4}}).png().toBuffer();
 expect(await countPixels(png,fixture.rgb,fixture.tolerance)).toBe(1);
 expect(await countPixels(png,[255,0,0],fixture.tolerance)).toBe(1);
 expect(await countPixels(png,[0,255,0],fixture.tolerance)).toBe(0);
});
