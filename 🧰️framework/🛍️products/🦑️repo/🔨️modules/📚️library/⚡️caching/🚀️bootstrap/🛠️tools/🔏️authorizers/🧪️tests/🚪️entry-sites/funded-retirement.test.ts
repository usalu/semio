import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {closureEntrySitesV1} from "../../🧭️sites/🟦️.ts";

test("funded retirement loader has only exact sealed entry sites",()=>{
 const path="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts";
 const entries=closureEntrySitesV1(path,readFileSync(path,"utf8"));
 expect(entries.filter(entry=>entry.specifier===null)).toEqual([]);
 expect(entries.map(entry=>entry.specifier)).toContain("./🪦️funded-retirement/🟦️.ts");
 expect(entries.map(entry=>entry.specifier)).toContain("./🪦️funded-retirement/📓️intent/🟦️.ts");
 expect(readFileSync(path,"utf8")).toContain('new URL("./🪦️funded-retirement/🔣️schema.json",import.meta.url)');
});
