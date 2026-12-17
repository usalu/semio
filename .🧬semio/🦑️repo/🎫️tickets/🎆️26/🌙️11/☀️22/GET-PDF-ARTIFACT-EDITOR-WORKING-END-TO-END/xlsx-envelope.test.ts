import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";

test("the observed XLSX Commands source fits only its authored envelope",()=>{
 const policy=JSON.parse(readFileSync(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"),"utf8"));
 const rows=policy.definitions?policy.definitions:policy;
 const found:unknown[]=[];
 const visit=(value:unknown):void=>{if(!value||typeof value!=="object")return;if((value as {packageName?:string}).packageName==="semio-s-artifact-stdio-xlsx-base-commands")found.push(value);for(const child of Object.values(value))visit(child);};
 visit(rows);
 const db=new Database(":memory:");
 try{
  expect(found).toHaveLength(1);
  const row=found[0] as {maxSourceBytes:number;maxSourceFiles:number;maxActiveLines:number};
  expect(db.query("select ? >= 270186 and ? >= 23 and ? >= 4006 as admitted").get(row.maxSourceBytes,row.maxSourceFiles,row.maxActiveLines)).toEqual({admitted:1});
  expect(row.maxActiveLines).toBe(4096);
 }finally{db.close();}
});
