import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
const read=(name:string)=>JSON.parse(readFileSync(new URL(name,import.meta.url),"utf8"));
test("original JSON receiving matches the independent JSON parser and canonical byte corpus",()=>{
 const law=read("../🔣️.json") as {cases:{name:string;header:string;wire:string;value:unknown;canonical:boolean;wellFormed:boolean}[];terminalDropBytes:number};
 expect(new Ajv({strict:true}).compile(read("../🧬️schema/🔣️.json"))(law)).toBe(true);
 for(const row of law.cases){const body=row.wire.slice(row.header.length);let value:unknown;let parsed=true;try{value=JSON.parse(body)}catch{parsed=false}expect(parsed&&row.wire.startsWith(row.header)).toBe(row.wellFormed);if(parsed){expect(value).toEqual(row.value);expect(row.header+JSON.stringify(value)===row.wire).toBe(row.canonical)}else{expect(row.canonical).toBe(false)}}
 expect(law.terminalDropBytes).toBe(0);
});
