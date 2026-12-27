/** 🧫️ Typography extents and stored form follow the language-neutral law shared with the native twin. */
import {describe,expect,it} from "vitest";
import {canonicalTextTypography,parseDrawingTextTypography,textFallbackRectangle} from "../🟦️.ts";
import law from "./🔣️.json";
describe("text typography",()=>{
  it("measures the fallback block",()=>{for(const row of law.extents)expect(textFallbackRectangle(row.content,row.size,parseDrawingTextTypography(row.typography)),row.name).toEqual(row.rectangle);});
  it("stores no defaults",()=>{for(const row of law.canonical)expect(canonicalTextTypography(row.typography as never)??null).toEqual(row.stored);});
  it("refuses out-of-range members",()=>{for(const value of [{boxWidth:-1},{lineHeight:0},{align:"justify"},{weight:0},{weight:400.5}])expect(()=>parseDrawingTextTypography(value)).toThrow();});
});
