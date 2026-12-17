import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {admitDarwinRustCompilerCaseModeV1} from "../🟦️.ts";
import rows from "./🪞️case-modes.json" with {type:"json"};

test("Rust compiler partition admits only the declared case-sensitive mode, matching the Python oracle",()=>{
 const path=(name:string)=>fileURLToPath(new URL(name,import.meta.url)),run=spawnSync("python3",["-I",path("./🪞️case-modes.py"),path("../🧬️schema/🔣️.json"),path("./🪞️case-modes.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as {id:string;accepted:boolean}[];
 rows.forEach((row,index)=>{
  let accepted=true;try{admitDarwinRustCompilerCaseModeV1(row.caseMode);}catch{accepted=false;}
  expect(accepted,row.id).toBe(row.accepted);expect(oracle[index],row.id).toEqual({id:row.id,accepted:row.accepted});
 });
});
