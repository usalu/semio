import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import {Validator} from "jsonschema";
const root="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/➕️add-node-and-brush-part/🧪️tests/";
const read=p=>JSON.parse(readFileSync(root+p,"utf8")),data=read("🔣️catalog-index.json");assert(new Validator().validate(data,read("🔣️catalog-index.schema.json")).valid);
for(const c of data.cases){const index=c.rows.findIndex(row=>row===c.wanted);assert.equal(index<0?null:index,c.expected,c.id);const wanted=Buffer.from(c.wanted);for(const row of c.rows){const bytes=Buffer.from(row);let same=bytes.length===wanted.length;for(let offset=0;same&&offset<bytes.length;offset+=c.page){const count=Math.min(c.page,bytes.length-offset);assert(count<=c.page);same=bytes.subarray(offset,offset+count).equals(wanted.subarray(offset,offset+count));}assert.equal(same,row===c.wanted,c.id);}}
console.log("schema and independent UTF-8 byte lookup reference passed");
