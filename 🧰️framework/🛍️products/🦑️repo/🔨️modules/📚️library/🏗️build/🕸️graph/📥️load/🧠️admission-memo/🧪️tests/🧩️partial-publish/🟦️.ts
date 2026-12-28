/** 🧩️ Contract: the owner facts a process holds for a scope (seeded here, as a farm or giant child answer lands) are appended as partial memo segments that the next read lends from; a second publication writes only the owners new since the first.
 * @see ../../../🟦️.ts `publishPartialAdmissionMemoV1` */
import {expect,test} from "bun:test";
import {mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {publishPartialAdmissionMemoV1,selectedAdmissionFactsV1} from "../../../🟦️.ts";
import {createPartialSegmentWriterV1} from "../../🧩️segments/🟦️.ts";
import {loadedGraphAdmissionFormatV1} from "../../../../🔐️authority/🟦️.ts";

const row=(path:string,version:number)=>({kind:"file",path,fact:{version}});
const suffixesOf=(file:string)=>JSON.parse(readFileSync(file,"utf8")).owners.map((owner:{suffix:string})=>owner.suffix).sort();

test("seeded owner facts are published as segments and only new owners are written the second time",async()=>{
 const root=mkdtempSync(join(tmpdir(),"partial-publish-")),scope="p".repeat(64),writer=createPartialSegmentWriterV1({directory:root,scope,format:loadedGraphAdmissionFormatV1,maximumBytes:1<<20});
 try{
  expect(await publishPartialAdmissionMemoV1(scope,writer)).toEqual({owners:0,fresh:0,published:undefined});
  selectedAdmissionFactsV1.seed(scope,"giant\0[[],[]]",{closure:"giant"},[row("/w/giant/project.json",1),row("/w/giant/src.ts",2)]);
  selectedAdmissionFactsV1.seed(scope,"small\0[[],[]]",{closure:"small"},[row("/w/small/project.json",3)]);
  expect(await publishPartialAdmissionMemoV1(scope,writer)).toEqual({owners:2,fresh:2,published:true});
  selectedAdmissionFactsV1.seed(scope,"third\0[[],[]]",{closure:"third"},[row("/w/third/project.json",4)]);
  expect(await publishPartialAdmissionMemoV1(scope,writer)).toEqual({owners:3,fresh:1,published:true});
  const files=readdirSync(root).filter(name=>name.includes(".partial.")).sort();
  expect(files.map(name=>suffixesOf(join(root,name)))).toEqual([["giant\0[[],[]]","small\0[[],[]]"],["third\0[[],[]]"]]);
  expect(JSON.parse(readFileSync(join(root,files[0]!),"utf8")).partial).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an unwritable directory is answered with a reason, never thrown",async()=>{
 const scope="q".repeat(64),writer=createPartialSegmentWriterV1({directory:"/dev/null/never",scope,format:loadedGraphAdmissionFormatV1,maximumBytes:1<<20});
 selectedAdmissionFactsV1.seed(scope,"a\0[[],[]]",{closure:"a"},[row("/w/a/project.json",1)]);
 const result=await publishPartialAdmissionMemoV1(scope,writer);
 expect(result.fresh).toBe(1);expect(result.published).toBeUndefined();
});
