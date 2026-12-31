/** 🧪 Checks the relocated proof composes without changing the parent map. */
import {expect,test} from "bun:test";
import {dirname,resolve} from "node:path";
import {columnQtoDonorPath,columnQtoDonorUpdates} from "./ifc4-column-qto-donor-overlay.ts";
import {columnQtoFixture} from "./ifc4-column-qto-fixture.ts";
const marker=resolve(import.meta.dirname,"unrelated-virtual.ts"),base=new Map([[marker,"preserved"]]),updates=columnQtoDonorUpdates(base);
Bun.plugin({name:"column-qto-donor",setup(builder){builder.onResolve({filter:/[.]ts$/u},({path,resolveDir,importer})=>{const target=resolve(resolveDir??dirname(importer),path);if(updates.has(target))return {path:target}});for(const [path,contents] of updates){const escaped=[...path].map(c=>".*+?^${}()|[]\\".includes(c)?"\\"+c:c).join("");builder.onLoad({filter:new RegExp("^"+escaped+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}});
const {planColumnQtoDepth}=await import(columnQtoDonorPath);
test("supplied virtual map retains unrelated updates and computes native quantities",async()=>{expect(base.has(columnQtoDonorPath)).toBe(false);expect(updates.get(marker)).toBe("preserved");const {before,after}=columnQtoFixture("inches"),plan=await planColumnQtoDepth(before,512n,"144.",{signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}});expect(plan.after).toBe(after);expect(plan.fields.map((field:any)=>Number(field.id))).toEqual([509,1038,1040,1041]);expect(columnQtoDonorUpdates(updates).get(columnQtoDonorPath)).toBe(updates.get(columnQtoDonorPath))});
