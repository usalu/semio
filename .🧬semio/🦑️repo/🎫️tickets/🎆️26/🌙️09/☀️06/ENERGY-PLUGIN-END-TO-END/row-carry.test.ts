import {test,expect} from "bun:test";
import {produce} from "immer";
import Ajv from "ajv";
import data from "./row-carry.fixture.json" with {type:"json"};
test("same-id replacements carry the preceding private root",()=>{
 const schema={type:"object",required:["before","updates","after"],properties:{before:{type:"array"},updates:{type:"array"},after:{type:"array"}}};
 expect(new Ajv().validate(schema,data)).toBe(true);
 const original=structuredClone(data.before);
 const actual=data.updates.reduce((rows,change)=>produce(rows,draft=>{draft[change.rank]!.value=change.value}),data.before);
 expect(actual).toEqual(data.after);expect(data.before).toEqual(original);
 expect(actual.map(x=>x.id)).toEqual(original.map(x=>x.id));
 expect(actual[1]).toBe(data.before[1]);
});
