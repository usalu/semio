/** 🧪 Proves the standalone installed-source composition. */
import {expect,test} from "bun:test";
import {dirname} from "node:path";
import cases from "./IFC4-QUANTITY-SET-CASES.json";
import {quantitySetUpdates} from "./ifc4-quantity-set-overlay.ts";
import {wallQuantityProofPath} from "./ifc4-rail-proof-passes.ts";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";
const updates=quantitySetUpdates();
Bun.plugin({name:"quantity-set-installed",setup(builder){for(const [file,contents] of updates){const escaped=file.replace(/[.*+?^${}()|[\]\\]/g,"\\$&");builder.onLoad({filter:new RegExp("^"+escaped+"$")},()=>({contents,loader:"ts",resolveDir:dirname(file)}))}}});
const {planRailDepth}=await import(wallQuantityProofPath),control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("installed proof resolves the reversed set without altering its authored order",async()=>{const {metres}=await buildRailMmFixture(),old="("+cases.canonical.map(n=>"#"+n).join(",")+")",permuted="("+cases.orderings[1].map(n=>"#"+n).join(",")+")",source=metres.replace(old,permuted);expect(source).not.toBe(metres);const plan=await planRailDepth(source,219n,"3.5",control);expect(plan.quantityIds.map(Number)).toEqual(cases.canonical);expect(plan.fields.map((f:any)=>Number(f.id))).toEqual(cases.fields);expect(plan.after).toContain(permuted);expect((await planRailDepth(plan.after,219n,"2.8",control)).after).toBe(source)});
