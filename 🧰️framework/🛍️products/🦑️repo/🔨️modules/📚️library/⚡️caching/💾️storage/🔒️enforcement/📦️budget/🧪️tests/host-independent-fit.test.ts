import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repositoryPartitionBaseDirectoryV1,requireRepositoryPartitionFitsHostV1,type RepositoryCachePartitionIdV1} from "../🟦️.ts";
import {pinHostFreeBytesForSizingV1,pinVolumeBytesForSizingV1} from "../📐️elastic/🟦️.ts";
import policy from "../🔣️policy.json" with {type:"json"};
import cases from "./host-independent-fit.json" with {type:"json"};
import {setAsideMachineStateV1} from "../🚧️fence/🟦️.ts";
import {requireOwnTestStateV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🛑️stray/🟦️.ts";

const restore=setAsideMachineStateV1();
afterAll(restore);
requireOwnTestStateV1(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());

test("a partition checks only its own host fit",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select (?1 != 0 or ?2 = 0 or ?3 >= ?2 + 67108864) as admitted");
 for(const row of cases){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fit-")),partition=row.partition as RepositoryCachePartitionIdV1;
  try{
   pinHostFreeBytesForSizingV1(row.freeBytes);pinVolumeBytesForSizingV1(250685575168);
   if("born" in row&&row.born){const directory=repositoryPartitionBaseDirectoryV1(root,partition);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"image.json"),JSON.stringify({maximumPhysicalBytes:67108864}));}
   const needs=(policy.partitions as Record<string,{needBytes?:Record<string,number>}>)[partition]?.needBytes?.[process.platform]??0;
   const expected=Boolean((oracle.get(Number("born" in row&&row.born),needs,row.freeBytes) as {admitted:number}).admitted);
   let refused:unknown;try{requireRepositoryPartitionFitsHostV1(root,partition);}catch(error){refused=error;}
   expect(expected,row.name).toBe(row.admitted);expect(refused===undefined,row.name).toBe(expected);
   if(!expected)expect(refused).toMatchObject({code:"image-does-not-fit-host",partition});
  }finally{pinHostFreeBytesForSizingV1(undefined);pinVolumeBytesForSizingV1(undefined);rmSync(root,{recursive:true,force:true});}
 }
});
