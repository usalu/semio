import {expect,test} from "bun:test";
import base64 from "base64-js";
import {readFileSync} from "node:fs";

test("table import shared payloads match the independent base64 codec",()=>{
 const file="✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/table-import-decode.json";
 const cases=JSON.parse(readFileSync(file,"utf8")) as {name:string;payload:string;expected?:string;invalid?:boolean}[];
 for(const row of cases.filter(row=>!row.invalid)){
  const payload=row.payload,comma=payload.indexOf(","),head=payload.startsWith("data:")?payload.slice(5,comma):"",body=payload.startsWith("data:")?payload.slice(comma+1):payload;
  const bytes=head.endsWith(";base64")?base64.toByteArray(body.trim()):new TextEncoder().encode(body);
  expect(new TextDecoder().decode(bytes),row.name).toBe(row.expected);
 }
});
