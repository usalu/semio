import {expect, test} from "bun:test";
import Ajv from "ajv";
import cases from "./wfc-packed-viewport.json" with {type:"json"};
import schema from "./wfc-packed-viewport.schema.json" with {type:"json"};
import {packedViewportCasesV1, browserContextTouchV1} from "./wfc-browser-options.ts";

test("packed viewport selection keeps defaults and adds touch tablets explicitly",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 expect(packedViewportCasesV1()).toEqual(cases.filter(row=>row.default));
 expect(packedViewportCasesV1("tablet")).toEqual(cases.filter(row=>row.name.startsWith("tablet-")));
 for(const row of packedViewportCasesV1("tablet")){
  expect(row.touch).toBe(true);
  expect(browserContextTouchV1("chromium",false,row.touch)).toEqual({isMobile:false,hasTouch:true});
  expect(browserContextTouchV1("firefox",false,row.touch)).toEqual({hasTouch:true});
 }
 expect(()=>packedViewportCasesV1("unknown")).toThrow();
});
