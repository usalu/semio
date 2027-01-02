import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { assertBrowserSuiteDependenciesV1, BROWSER_SUITE_FILES_V1 } from "./bim-browser-suite.mjs";
import { sheetArrangeCropV1, sheetArrangeFixtureV1, sheetArrangeViewportV1 } from "./bim-sheet-cropped-arrange-fixture.ts";
import { sheetCroppedArrangeScopeFilesV1 } from "./bim-sheet-cropped-arrange-proof.ts";

function input() {
  return {
    viewports: { [sheetArrangeViewportV1]: {sheet:"sh-plans",view:"v-plan-st-ground",position:{x:143.70000000000002,y:20},scale:100,crop:structuredClone(sheetArrangeCropV1)}, other:{sheet:"sh-plans",view:"other"} },
    views: {"v-plan-st-ground":{kind:"Plan",storey:"st-ground"}},
    sheets: {"sh-plans":{paper:{Iso:{size:"A2"}},orientation:"Landscape"}},
    text_notes: {"note-g-site":{text:"Check the plinth level on site"}},
  };
}

test("House fixture is isolated and refuses changed crop, legend or annotation",()=>{
  const original=input(), fixture=sheetArrangeFixtureV1(original);
  expect(Object.keys(fixture.viewports)).toEqual([sheetArrangeViewportV1]);
  expect(Object.keys(original.viewports)).toHaveLength(2);
  for(const mode of ["crop","legend","symbols","template","note","sheet"]){
    const changed:any=input();
    if(mode==="crop")changed.viewports[sheetArrangeViewportV1].crop.min.x=1;
    if(mode==="legend")changed.views["v-plan-st-ground"].colour_fill="a";
    if(mode==="symbols")changed.views["v-plan-st-ground"].symbol_legend=true;
    if(mode==="template")changed.views["v-plan-st-ground"].template="other";
    if(mode==="note")changed.text_notes["note-g-site"].text="other";
    if(mode==="sheet")changed.sheets["sh-plans"].orientation="Portrait";
    expect(()=>sheetArrangeFixtureV1(changed),mode).toThrow();
  }
});

test("20 percent cropped width drag independently chooses scale 125",()=>{
  using db=new Database(":memory:");
  const row=db.query("WITH scales(s) AS (VALUES (1),(2),(5),(10),(20),(25),(50),(75),(100),(125),(150),(200),(250),(500),(1000)) SELECT s FROM scales ORDER BY abs(ln(s)-ln(?1*?2/(?2+?3))) LIMIT 1").get(100,103.7,-20.74);
  expect(row).toEqual({s:125});
});

test("scoped mounted script has a complete authored dependency closure",async()=>{
  const files=await Promise.all(sheetCroppedArrangeScopeFilesV1.map(async path=>({path,bytes:await readFile(join(import.meta.dirname,path))})));
  expect(()=>assertBrowserSuiteDependenciesV1(files,[...BROWSER_SUITE_FILES_V1,...sheetCroppedArrangeScopeFilesV1])).not.toThrow();
});
