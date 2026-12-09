import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import suite from "./🔣️.json" with {type:"json"};
import {hostAwakeSinceV1} from "../../💾️store/🟦️.ts";

/** 💤️ Contract: a sleep is detected on every platform by the clock that stood still (the process clock on macOS and Linux, the uptime counter on Windows), the verdict equals an independent Python model, and the drift threshold is the declared one.
 * @see ./🐍️.py */
test("the shared sleep scenarios hold for the detector and equal the Python model",()=>{
 expect(suite.sleepDriftMs).toBe(schema.definitions.StoreProtocol.const.sleepDriftMs);
 const result=spawnSync(requirePinnedTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(suite),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const answers=JSON.parse(result.stdout) as {wake:boolean}[];
 suite.cases.forEach((row,index)=>{
  const directory=mkdtempSync(join(tmpdir(),"sleep-"));
  try{
   let wall=1_000_000,clocks=row.sourceDeltas.map(()=>0);
   const detect=hostAwakeSinceV1(join(directory,"awake.json"),()=>wall,()=>clocks);
   expect(detect(),row.name).toBeUndefined();
   wall+=row.wallDelta;clocks=clocks.map((value,at)=>value+row.sourceDeltas[at]!);
   expect(detect()!==undefined,row.name).toBe(row.wake);
   expect(answers[index]!.wake,row.name).toBe(row.wake);
   if(row.wake)expect(detect(),row.name).toBe(wall);
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
});

test("a process that started after the wake learns it from the shared file",()=>{
 const directory=mkdtempSync(join(tmpdir(),"sleep-")),file=join(directory,"awake.json");
 try{
  let wall=1_000_000,clock=0;
  const first=hostAwakeSinceV1(file,()=>wall,()=>[clock]);first();
  wall+=53*60_000;clock+=10;const woke=wall;expect(first()).toBe(woke);
  wall+=100;clock+=100;
  expect(hostAwakeSinceV1(file,()=>wall,()=>[clock])()).toBe(woke);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the real clocks of this host show no sleep between two looks",()=>{
 const directory=mkdtempSync(join(tmpdir(),"sleep-"));
 try{const detect=hostAwakeSinceV1(join(directory,"awake.json"),Date.now);detect();expect(detect()).toBeUndefined();}finally{rmSync(directory,{recursive:true,force:true});}
});
