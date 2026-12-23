import {expect,test} from "bun:test";
import Ajv2020 from "ajv";
import fixture from "../🧫️fixtures/🖱️menu/🔣️.json";
import schema from "../../🧬️schema/🔣️.json";
import {drawingContextMenuGroups,drawingSelectionActionAvailable} from "../../🟦️.ts";

test("context menu groups follow the neutral cases and offer only eligible commands",()=>{
 const validate=new Ajv2020({strict:true}).compile(schema),clipboard=new Set(["copy","cut","copyAsSvg","copyAsPng","paste","pasteInPlace","pasteInFront","pasteBehind","replaceImage"]);
 for(const row of fixture.cases){
  validate(row.selection);
  expect({case:row.name,errors:validate.errors}).toEqual({case:row.name,errors:null});
  const groups=drawingContextMenuGroups(row.selection,row.owns);
  expect(groups).toEqual(row.expected);
  for(const operation of groups.flat())if(!clipboard.has(operation))expect(drawingSelectionActionAvailable(row.selection,operation)).toBe(true);
 }
});
