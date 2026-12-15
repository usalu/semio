import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {writeFileSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {formatHostWardenHoldersV1} from "../../🛡️warden/🟦️.ts";
import {hostCapacityRefusalV1} from "../../📏️decision/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🧬️vectors.json" with {type:"json"};

const here=import.meta.dir;

test("the holders of a refusal are the largest others of the warden, cut and joined as the vectors say",()=>{
 for(const row of vectors.cases)expect(formatHostWardenHoldersV1({others:row.others})).toBe(row.holders);
 expect(formatHostWardenHoldersV1(null)).toBe("");
});

test("an independent python oracle gives the same text for every vector",()=>{
 const scratch=mkdtempSync(join(tmpdir(),"holders-")),limit=join(scratch,"limit.json");
 try{
  writeFileSync(limit,JSON.stringify(schema.definitions.RefusalHolders.const));
  const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧬️vectors.json"),limit],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  expect(JSON.parse(run.stdout)).toEqual(vectors.cases.map(row=>row.holders));
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

test("the refusal that names its holders exists in both languages and carries the names",()=>{
 const values={operation:"repo run",minimum:2048,possible:1333,floor:3276,total:16384,foreign:11775,needed:5324,seconds:180,holders:"Claude 2963 MB, fseventsd 2362 MB"};
 expect(hostCapacityRefusalV1("en","memoryUnreachableNamed",values).message).toContain("mainly Claude 2963 MB, fseventsd 2362 MB");
 expect(hostCapacityRefusalV1("de","memoryUnreachableNamed",values).message).toContain("vor allem von Claude 2963 MB, fseventsd 2362 MB");
 expect(hostCapacityRefusalV1("en","memoryUnreachable",values).message).not.toContain("mainly");
});
