import {expect,test} from "bun:test";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🗂️plugin-registry/🧪️tests/🔣️topic.json";

test("the prior activation rule omits the matching provider",()=>{
 const row=fixture.cases.find(value=>value.name==="matching")!;
 const old=row.events.length===0&&row.contributes.some(topic=>row.consumes.includes(topic));
 expect(old).toBe(false);expect(row.selected).toBe(true);
});
