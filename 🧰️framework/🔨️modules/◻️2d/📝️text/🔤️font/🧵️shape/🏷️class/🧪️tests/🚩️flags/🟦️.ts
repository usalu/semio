/** 🏷️ Every lookup flag passes over exactly the glyphs the font's own tables say. */
import {expect,test} from "bun:test";
import law from "./🧫️fixtures/🔣️.json";
import {classify} from "./⚖️laws/🟦️.ts";

const bytes=async()=>new Uint8Array(await Bun.file(new URL(law.font,new URL("../../../../../../../../",import.meta.url))).arrayBuffer());

test("lookup flags pass over the glyphs the font's glyph definition states",async()=>{
  const font=await bytes();
  for(const{class:glyphClass,skipped,...row}of law.cases)expect(classify(font,row),JSON.stringify(row)).toEqual({class:glyphClass,skipped});
});
test("a broken glyph definition is refused with its reason",async()=>{
  const font=await bytes();
  for(const row of law.refused)expect(()=>classify(font,row),row.name).toThrow(row.reason);
});
