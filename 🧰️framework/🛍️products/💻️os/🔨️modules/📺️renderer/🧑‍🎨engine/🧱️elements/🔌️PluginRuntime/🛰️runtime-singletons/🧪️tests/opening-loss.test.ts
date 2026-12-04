import { expect,test } from "bun:test";
import { createOpeningLossRegistry } from "../opening-loss.ts";
test("worker loss cancels opening owners without reporting mounted instances",()=>{const r=createOpeningLossRegistry(),seen:string[]=[];const off=r.register("a",()=>seen.push("a"));r.register("b",()=>seen.push("b"));r.lost(["a","foreign"]);r.lost(["a"]);off();expect(seen).toEqual(["a"]);r.lost(["b"]);expect(seen).toEqual(["a","b"])});
test("an old unsubscribe cannot remove a replacement owner",()=>{const r=createOpeningLossRegistry(),seen:string[]=[];const off=r.register("a",()=>seen.push("old"));r.lost(["a"]);r.register("a",()=>seen.push("new"));off();r.lost(["a"]);expect(seen).toEqual(["old","new"])});
