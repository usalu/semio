import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import {createNativeStorageJournalProjectionV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import {isRepoErrorV1,type RepoErrorV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import vectors from "./🔣️.json";

type Vector={id:string;lines?:unknown[];raw?:string;schemaValid?:boolean[];verdict:"ok"|"incompatible"|"none";line:number|null};
const cases=vectors.cases as Vector[];
const text=(row:Vector):string=>row.raw??(row.lines??[]).map(line=>JSON.stringify(line)+"\n").join("");
const event=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/Event"});

test("every vector line is accepted or refused by the closed event schema under an independent Ajv exactly as the vectors state",()=>{
 for(const row of cases)(row.lines??[]).forEach((line,index)=>expect(event(line),`${row.id} line ${index+1}`).toBe(row.schemaValid![index]));
});

test("the build projection reaches the verdict of every vector and names the first refused line in a typed refusal that the Rust doctor reproduces",()=>{
 const projection=createNativeStorageJournalProjectionV1();
 for(const row of cases){
  let failure:unknown;
  try{projection.project({version:1,text:text(row),capacityBytes:1<<30},()=>{});}catch(error){failure=error;}
  if(row.verdict==="ok"){expect(failure,row.id).toBeUndefined();continue;}
  expect(isRepoErrorV1(failure),row.id).toBe(true);
  const refusal=failure as RepoErrorV1;
  if(row.verdict==="none"){expect(refusal.key,row.id).toBe("native-build.storage.incomplete-native-cleanup-journal-retained");continue;}
  expect(refusal.key,row.id).toBe("native-build.storage.native-storage-journal-line-refused");
  expect(refusal.values.line,row.id).toBe(row.line!);
 }
});
