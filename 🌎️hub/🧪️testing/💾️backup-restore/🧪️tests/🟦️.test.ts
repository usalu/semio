import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {join,resolve,sep} from "node:path";
import cases from "./🔣️.json";
import {hubArchiveArgumentsV1} from "../📦️archive/🟦️.ts";
import listingCases from "./📋️listing.json";
import {loadProductFunctionsV1} from "../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";

test("archive arguments stay relative to each issued diagnostics root",()=>{
 const validate=new Ajv().compile({type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",minItems:2,items:{type:"object",required:["id","operation","expected"],additionalProperties:false,properties:{id:{type:"string"},operation:{enum:["create","restore"]},expected:{type:"array",items:{type:"string"}}}}}}});
 expect(validate(cases)).toBe(true);
 const parent=resolve("workspace-🧬","candidate"),original=join(parent,"original"),restored=join(parent,"restored"),archive=join(original,"backup.tar"),db=new Database(":memory:");
 try{for(const row of cases.cases){const cwd=row.operation==="create"?original:restored,actual=hubArchiveArgumentsV1(row.operation as "create"|"restore",cwd,archive,join(cwd,"data"));const expected=row.expected.map(value=>value.replaceAll("/",sep));expect(actual).toEqual(expected);expect(db.query("select ? = ? as equal").get(JSON.stringify(actual),JSON.stringify(expected))).toEqual({equal:1});}}finally{db.close();}
});

test("backup snapshot requires an exact directory listing row from a successful response", async () => {
 const db=new Database(":memory:"),spaceId="space-12";
 try{
  for(const row of listingCases){
   const unlisted={status:200,bytes:Uint8Array.of(17)};
   const {snapshot}=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["snapshot"],{
    hubProbeCall:async(_origin:string,_method:string,path:string)=>path==="/directory/spaces"?{status:row.status,json:row.body}:unlisted,
   });
   const sql=db.query("SELECT ?1=200 AND json_type(?2)='array' AND EXISTS (SELECT 1 FROM json_each(?2) WHERE json_extract(value,'$.space.id')=?3) AS listed");
   expect(sql.get(row.status,JSON.stringify(row.body),spaceId),row.id).toEqual({listed:Number(row.expected)});
   const actual=await snapshot("http://127.0.0.1","token",spaceId,"document");
   expect(actual.spaceListed,row.id).toBe(row.expected);
  }
 }finally{db.close();}
});
