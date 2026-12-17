import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import document from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readDiskWatermarkPolicyV1,resolveDiskWatermarksV1,diskWatermarkReclaimV1,awaitDiskWatermarkV1,diskFactsInodeMarksV1,decideDiskWatermarkV1} from "../🟦️.ts";
import admission from "./📂️directory.json" with {type:"json"};

test("directory policy validates and retains platform watermarks and reclaim ordering",()=>{
 expect(new Ajv({strict:false}).validate(schema,document)).toBe(true);
 const policy=readDiskWatermarkPolicyV1(document);
 for(const platform of ["darwin","linux","win32"] as const){
  const marks=resolveDiskWatermarksV1({platform,totalBytes:1024**4,policy});
  expect(marks.hardBytes).toBeLessThan(marks.softBytes);
  expect(diskWatermarkReclaimV1("soft",0,marks,policy).arguments).toContain(`--area=${policy.levels.soft.areas.join(",")}`);
  expect(diskWatermarkReclaimV1("hard",0,marks,policy,"bytes",undefined,"worker").arguments).toContain(`--area=${policy.workerAreas.join(",")}`);
 }
});

test("directory admission counts all requested bytes on the host",async()=>{
 const marks={softBytes:200,hardBytes:100,hysteresisBytes:10,targetBytes:210};
 const oracle=new Database(":memory:");
 for(const row of admission){
  const result=await awaitDiskWatermarkV1({facts:()=>({partition:"/",totalBytes:1000,freeBytes:row.free}),marks:()=>marks,state:()=>null,needBytes:row.need,now:()=>0,sleep:async()=>{}});
  expect(result.outcome).toBe(row.outcome);
  expect(result.outcome==="clear").toBe(Boolean((oracle.query("select ? >= 100 + ? as clear").get(row.free,row.need) as {clear:number}).clear));
 }
 oracle.close();
});

test("inode pressure still starts a hard inode reclaim",()=>{
 const policy=readDiskWatermarkPolicyV1(document),marks={softBytes:200,hardBytes:100,hysteresisBytes:10,targetBytes:210};
 const inodeMarks=diskFactsInodeMarksV1({partition:"/",totalBytes:1000,freeBytes:500,totalFiles:1000000,freeFiles:1},policy)!;
 const decision=decideDiskWatermarkV1({freeBytes:500,marks,memory:{level:"ok"},nowMs:0,mode:"enforce",inodes:{freeFiles:1,marks:inodeMarks},policy});
 expect(decision).toMatchObject({level:"hard",driver:"inodes",action:"start"});
 expect(diskWatermarkReclaimV1("hard",500,marks,policy,"inodes",{freeFiles:1,marks:inodeMarks}).arguments).toContain("--resource=inodes");
});
