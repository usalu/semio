/** 🕳️ The unsupported features of shipped fonts are the ones their own tables state. */
import {expect,test} from "bun:test";
import law from "./🧫️fixtures/🔣️.json";
import {unsupportedFontFeatures} from "../🟦️.ts";

const framework=new URL("../../../../../../../",import.meta.url);

test("unsupported features are named from the font's tables and hostile bytes end quietly",async()=>{
  for(const row of law.fonts){
    const bytes=new Uint8Array(await Bun.file(new URL(row.font,framework)).arrayBuffer());
    expect(unsupportedFontFeatures(bytes),row.font).toEqual(row.features);
    expect(()=>unsupportedFontFeatures(bytes.subarray(0,bytes.length>>1))).not.toThrow();
  }
  expect(unsupportedFontFeatures(new Uint8Array([0,1,0,0,255,255]))).toEqual([]);
});
