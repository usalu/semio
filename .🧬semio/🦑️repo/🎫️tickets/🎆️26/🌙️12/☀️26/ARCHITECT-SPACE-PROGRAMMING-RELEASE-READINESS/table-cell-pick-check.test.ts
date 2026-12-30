import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {tableCellPickV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/table-cell-pick.ts";
const path="🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🧪️tests/🧫️fixtures/table-cell-pick.json";
test("table pick matches native neutral vectors and UTF-8 framing",()=>{
 const fixture=JSON.parse(readFileSync(path,"utf8"));const schema={type:"object",required:["cases","invalid"],properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["id","window","table","scope","row","column"],properties:{id:{type:"string"},window:{type:"string",minLength:1},table:{type:"string",minLength:1},scope:{type:"string",minLength:1},row:{type:"integer",minimum:0,maximum:4294967295},column:{type:"integer",minimum:0,maximum:4294967295}}}},invalid:{type:"array",items:{type:"string"}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 for(const c of fixture.cases){const expected=`table-cell:${c.row}:${c.column}:${Buffer.byteLength(c.window)}:${Buffer.byteLength(c.table)}:${c.window}${c.table}${c.scope}`;expect(c.id).toBe(expected);expect(tableCellPickV1(c.id)).toEqual({row:c.row,column:c.column,window:c.window,table:c.table,scope:c.scope});}
 for(const id of fixture.invalid)expect(tableCellPickV1(id)).toBeNull();
 for(const id of ["table-cell:00:0:1:1:was","table-cell:0:01:1:1:was","table-cell:0:0:1:1:wa"])expect(tableCellPickV1(id)).toBeNull();
});
