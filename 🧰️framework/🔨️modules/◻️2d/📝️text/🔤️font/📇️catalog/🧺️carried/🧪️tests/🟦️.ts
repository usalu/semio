/** 🧺️ A carried font lays out exactly like the same file compiled in, hostile files end in a refusal, and a font goes with its last owner. */
import {expect,test} from "bun:test";
import {compareCarried,hostileEnds} from "./⚖️laws/🟦️.ts";
import {CarriedFonts} from "../🟦️.ts";
import law from "./🧫️fixtures/🔣️.json";

const framework=new URL("../../../../../../../",import.meta.url);
const read=async(url:URL)=>new Uint8Array(await Bun.file(url).arrayBuffer());

test("a bundled file loaded as carried bytes gives identical glyphs, outlines and line breaks",async()=>{
  for(const row of law.families){
    const{built,carried}=await compareCarried(law,row,framework,read);
    expect(carried,row.family).toEqual(built);
    expect(built.lines.length,row.family).toBeGreaterThan(1);
  }
},300000);
test("hostile files end in a refusal and the untouched file lays out",async()=>{
  for(const row of law.hostile)expect(await hostileEnds(law,row,framework,read),row.name).toBe(row.ends);
},300000);
test("faces are shared by root and released with their last owner",()=>{
  const fonts=new CarriedFonts<string>(2,100);
  expect(fonts.claim("a","one")).toBeUndefined();
  expect(fonts.insert("a","faces",60,"one")).toBe("faces");
  expect(fonts.claim("a","two")).toBe("faces");
  expect(()=>fonts.insert("b","more",60,"one")).toThrow("font.store-full");
  expect(fonts.release("one")).toEqual([]);
  expect(fonts.release("two")).toEqual(["faces"]);
  expect([fonts.size,fonts.bytes]).toEqual([0,0]);
});
