import {expect,test} from "bun:test";
import {testStoreIsolationReportV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧫️test-store-isolation/🟦️.ts";
test("scan",()=>{
 const report=testStoreIsolationReportV1("/Users/ueli/Documents/semio"),by=new Map<string,string[]>();
 for(const f of report.findings){const key=f.path.replace("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/","L/").replace("🧰️framework/🔨️modules/🏃️process/","P/");by.set(key,[...(by.get(key)??[]),String(f.line)]);}
 expect([...by].map(([k,v])=>k+" "+v.join(",")).join("\n")).toBe("");
},120000);
