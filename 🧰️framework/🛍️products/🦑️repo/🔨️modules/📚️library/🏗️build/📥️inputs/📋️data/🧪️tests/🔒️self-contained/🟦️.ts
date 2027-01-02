/** 🔒️ Contract: the source inventory module is loaded from its captured bytes (a data or blob URL), so it can import nothing relative: a relative import added to it makes every graph read fail at the worker start with "Captured inventory Source module load failed" (run 17, 2026-12-08).
 * @see ../../📥️load/🟨️.mjs */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {runtimeSourceUrlV1} from "../../../../../../../../../🔨️modules/⚙️runtime/🔬️source/🟦️.ts";

const source=new URL("../../🟨️.mjs",import.meta.url);

test("the captured source of the inventory module imports without a file location and has no relative import",async()=>{
 const bytes=readFileSync(source),captured=runtimeSourceUrlV1(bytes);
 try{
  const module=await import(captured.url);
  expect(typeof module.createSourceInventoryDataV1).toBe("function");
 }finally{captured.release();}
 expect(bytes.toString("utf8").match(/^\s*import[^;\n]*from\s*["']\.{1,2}\//gmu)??[]).toEqual([]);
});


test("portable captured bytes have the same behavior and source identity",async()=>{
 const bytes=readFileSync(source),captured=runtimeSourceUrlV1(bytes,{portable:true});
 try{
  const module=await import(captured.url);
  expect([captured.url, "file:///"+captured.url]).toContain(module.loadedSourceInventoryURLV1);
  expect(typeof module.createSourceInventoryDataV1).toBe("function");
 }finally{captured.release();}
});
