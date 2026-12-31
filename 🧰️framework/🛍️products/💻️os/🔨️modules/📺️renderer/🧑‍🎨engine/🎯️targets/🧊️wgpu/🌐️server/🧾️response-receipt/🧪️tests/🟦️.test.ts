import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🔣️.json" with { type: "json" };
import sessionSchema from "../../../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🧾️session/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import { parseServiceSession } from "../../../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🧾️session/🟦️.ts";
import { createWgpuResponseReceiptV1, readWgpuResponseReceiptV1 } from "../🟦️.ts";

const session = parseServiceSession(fixture.session);
const valid = new Ajv({strict:false}).addSchema(sessionSchema).compile(schema);
const expected = {session:session,variant:fixture.variant,profile:"prototype" as const};
test("receipt is canonical and independent schema accepts it",()=>{
 const a=createWgpuResponseReceiptV1(session,fixture.variant,"prototype",fixture.rows);
 const b=createWgpuResponseReceiptV1(session,fixture.variant,"prototype",[...fixture.rows].reverse());
 expect(a).toEqual(b);expect(valid(a)).toBe(true);
 expect(readWgpuResponseReceiptV1(a,expected)).toEqual(a);
 expect(readWgpuResponseReceiptV1({...a,rows:a.rows.map(({route,sha256})=>({sha256,route}))},expected)).toEqual(a);
 expect(a.rows.map(row=>row.route)).toEqual([...fixture.rows.map(row=>row.route)].sort());
});

test("paths, digests, duplicate routes and oversized rosters fail closed",()=>{
 for(const route of fixture.invalidRoutes)expect(()=>createWgpuResponseReceiptV1(session,fixture.variant,"prototype",[{route,sha256:"a".repeat(64)}]),route).toThrow();
 for(const sha256 of fixture.invalidHashes)expect(()=>createWgpuResponseReceiptV1(session,fixture.variant,"prototype",[{route:"/valid",sha256}]),sha256).toThrow();
 expect(()=>createWgpuResponseReceiptV1(session,fixture.variant,"prototype",[])).toThrow();
 expect(()=>createWgpuResponseReceiptV1(session,fixture.variant,"prototype",[fixture.rows[0]!,fixture.rows[0]!])).toThrow();
 expect(()=>createWgpuResponseReceiptV1(session,fixture.variant,"prototype",Array.from({length:513},(_,i)=>({route:`/x${i}`,sha256:"a".repeat(64)})))).toThrow();
});

test("receipt lookup refuses swaps, altered order and extra fields",()=>{
 const receipt=createWgpuResponseReceiptV1(session,fixture.variant,"prototype",fixture.rows);
 for(const replacement of [{...expected,session:{...session,id:"11234567-89ab-cdef-0123-456789abcdef"}},{...expected,session:{...session,pid:1235}},{...expected,session:{...session,owner:"other"}},{...expected,variant:"other"},{...expected,profile:"release" as const}])expect(()=>readWgpuResponseReceiptV1(receipt,replacement)).toThrow();
 expect(()=>readWgpuResponseReceiptV1({...receipt,rows:[...receipt.rows].reverse()},expected)).toThrow();
 expect(()=>readWgpuResponseReceiptV1({...receipt,extra:1},expected)).toThrow();
 expect(()=>createWgpuResponseReceiptV1({...session,id:"bad"},fixture.variant,"prototype",fixture.rows)).toThrow();
});
