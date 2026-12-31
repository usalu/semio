import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./border-selection.json";
import { worldSelectedBorderLookupV1 } from "../../🔗️instance-selection/🟦️.ts";

test("selected border lookup preserves the neutral selection law", () => {
 expect(new Ajv().validate({ type:"object", required:["selected","cases"], properties:{ selected:{type:"array",items:{type:"string"}}, cases:{type:"array",items:{type:"object",required:["id","interactionId","selected"],properties:{id:{type:"string"},interactionId:{type:["string","null"]},selected:{type:"boolean"}},additionalProperties:false}}}, additionalProperties:false }, fixture)).toBe(true);
 const selected = worldSelectedBorderLookupV1(fixture.selected);
 for (const row of fixture.cases) { const id = row.interactionId ?? row.id; expect(selected(id)).toBe(row.selected); expect(selected(id)).toBe(fixture.selected.includes(id)); }
});

test("repeated lookups consume a large selected roster once", () => {
 const values=Array.from({length:4000},(_,i)=>`id-${i}`); let visits=0;
 const tracked = new Proxy(values, { get(target,key,receiver) { if (key === Symbol.iterator) return function*(){ for (const value of target) { visits++; yield value; } }; return Reflect.get(target,key,receiver); } });
 const selected=worldSelectedBorderLookupV1(tracked);
 for(let i=0;i<4000;i++) expect(selected(`id-${i}`)).toBe(true);
 expect(visits).toBe(values.length);
});
