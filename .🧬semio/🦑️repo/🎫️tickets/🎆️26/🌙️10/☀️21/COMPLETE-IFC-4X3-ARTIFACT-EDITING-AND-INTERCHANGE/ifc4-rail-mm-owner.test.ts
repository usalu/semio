/** 📐 Proves native millimetre wall edits and exact six-field restoration. */
import {expect,test} from "bun:test";
import {planRailDepth} from "./ifc4-rail-mm-owner.ts";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("millimetres derive exact SI quantities and restore every original byte",async()=>{
 const {before,after}=await buildRailMmFixture();
 const p=await planRailDepth(before,219n,"3500.",control);
 expect(p.fields.map(f=>Number(f.id))).toEqual([214,627,629,630,631,632]);
 expect(p.fields.map(f=>f.after)).toEqual(["3500.","3500.","28.0","28.0","8.4","8.4"]);
 expect(p.after).toBe(after);
 expect(p.scales).toEqual({length:-3,area:0,volume:0});
 const undo=await planRailDepth(p.after,219n,"2800.",control);
 expect(undo.after).toBe(before);
 const scientific=await planRailDepth(before,219n,"3.5E3",control);
 expect(scientific.fields.map(f=>f.after)).toEqual(["3.5E3","3.5E3","28.0","28.0","8.4","8.4"]);
});
test("unsupported unit scales and inconsistent quantities or topology fail closed",async()=>{
 const {before}=await buildRailMmFixture();
 for(const [a,b] of [[".LENGTHUNIT.,.MILLI.",".LENGTHUNIT.,.CENTI."],[".AREAUNIT.,$",".AREAUNIT.,.MILLI."],[".VOLUMEUNIT.,$",".VOLUMEUNIT.,.MILLI."],["'GrossFootprintArea',$,$,2.4","'GrossFootprintArea',$,$,2.5"],["#213,#2,#128,2800.","#213,#2,#128,2900."],["#214));","#214,#214));"]]){
  const altered=before.replace(a,b);expect(altered).not.toBe(before);await expect(planRailDepth(altered,219n,"3500.",control)).rejects.toThrow();
 }
});
test("metre behavior and varied exact millimetre factors remain coherent",async()=>{
 const {metres,before}=await buildRailMmFixture();
 const metre=await planRailDepth(metres,219n,"3.5",control);
 expect(metre.fields.map(f=>f.after)).toEqual(["3.5","3.5","28.0","28.0","8.4","8.4"]);
 expect(metre.scales).toEqual({length:0,area:0,volume:0});
 for(const [depth,area,volume] of [["2500.","20.0","6.0"],["500.","4.0","1.2"],["3500.125","28.001","8.4003"]] as const){
  const plan=await planRailDepth(before,219n,depth,control);expect(plan.fields.map(f=>f.after)).toEqual([depth,depth,area,area,volume,volume]);
 }
});
