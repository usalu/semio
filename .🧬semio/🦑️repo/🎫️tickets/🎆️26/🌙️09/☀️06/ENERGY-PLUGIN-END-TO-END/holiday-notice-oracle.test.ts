import {test, expect} from "bun:test";
import Ajv from "ajv";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🗓️schedules/🧪️tests/holiday-notice.json" with {type:"json"};
test("holiday profile can differ despite matching a weekday or another season", () => {
 const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:2,items:{type:"object",required:["name","entries","notices"],properties:{name:{type:"string"},entries:{type:"array",items:{type:"string"}},notices:{const:1}}}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const profiles=(entries:string[])=>{const periods:Array<Record<string,number>>=[];let current:Record<string,number>={}, selected="";for(const entry of entries){if(entry.startsWith("Through:")){current={};periods.push(current)}else if(entry.startsWith("For:"))selected=entry.slice(4).trim();else if(!Number.isNaN(Number(entry)))current[selected]=Number(entry)}return periods};
 const a=profiles(fixture.cases[0]!.entries)[0]!; expect(a.Holiday).toBe(a.Monday);expect(a.Holiday).not.toBe(a.Tuesday);
 const b=profiles(fixture.cases[1]!.entries);expect(b[0]!.Holiday).toBe(b[0]!.AllDays);expect(b[1]!.Holiday).not.toBe(b[1]!.AllDays);
});
