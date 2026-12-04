import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {offloadDeadlineMillisecondsV1,offloadEmitKindsV1,offloadUnitLongDeadlineV1} from "../../📐️policy/🟦️.ts";

const cases=JSON.parse(readFileSync(new URL("./native-final.json",import.meta.url),"utf8")) as {types:string[];target:string|null;primary:boolean;emit:string[];long:boolean}[];

test("native primary linked finals get the linked execution deadline",()=>{
 for(const row of cases){
  const long=offloadUnitLongDeadlineV1(row.types,row.target??undefined,row.primary,row.emit);
  expect(long,JSON.stringify(row)).toBe(row.long);
  expect(offloadDeadlineMillisecondsV1(undefined,long)).toBe(row.long?1200000:90000);
 }
});

test("Cargo emit forms select a real link, not metadata",()=>{
 expect(offloadEmitKindsV1(["--emit=dep-info,link"])).toEqual(["dep-info","link"]);
 expect(offloadEmitKindsV1(["--emit","metadata=out,link"])).toEqual(["metadata","link"]);
 expect(offloadEmitKindsV1(["--emit=metadata"])).toEqual(["metadata"]);
});
