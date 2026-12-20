import {expect,spyOn,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {HOST_COMMITMENT_HOLDERS_V1,HostCommitmentTargetRefusedV1,describeHostCommitmentHoldersV1,type HostCommitmentHolderV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🚧️refusal.ts";
import {retireDeadCompilerBirthV1} from "../♻️retire/💀️birth.ts";
import {compilerLeftoverHoldersV1,realHolderPortsV1} from "../♻️retire/🫳️holders.ts";
import rows from "./holder-wait.json" with {type:"json"};

const declared={filesystemBytes:4096,maximumPhysicalBytes:8192};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}} as never;
const holder:HostCommitmentHolderV1={pid:4242,role:"image-lease",command:"cargo build",seconds:7};

test("a held leftover is waited for at the declared pace and bound, equal to an independent Python reading of the same schema",async()=>{
 const here=import.meta.dir,oracle=JSON.parse(spawnSync("python3",["-I",join(here,"holder-wait-oracle.py"),join(here,"holder-wait.json"),join(here,"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🧬️schema/🔣️.json")],{encoding:"utf8"}).stdout) as {result:string;pauses:number;waited:number|null}[];
 const notice=spyOn(console,"error").mockImplementation(()=>{});
 try{
  for(const [index,row] of rows.rows.entries()){
   let clock=0,judgements=0,pauses=0,namings=0;
   const ports={kind:()=>"directory",entries:()=>3,mounted:()=>true,published:()=>true,held:async()=>++judgements<=row.heldJudgements,geometry:()=>true,attach:async()=>true,healthy:async()=>true,detach:async()=>true,remove:()=>{},quarantine:async()=>true,holders:()=>{namings++;return [holder];},pause:async(milliseconds:number)=>{pauses++;clock+=milliseconds;},now:()=>clock};
   const actual=await retireDeadCompilerBirthV1("/x/p","/x/leases",control,declared,()=>true,ports as never),expected=oracle[index]!;
   if(expected.result==="held"){expect(actual,row.name).toEqual({verdict:"held",holders:[holder],waitedMilliseconds:expected.waited!});}
   else expect(actual,row.name).toBe(expected.result==="adopt"?"mounted":expected.result);
   expect(pauses,row.name).toBe(expected.pauses);
   expect(namings,row.name).toBe(row.heldJudgements===0?0:expected.result==="held"?2:1);
  }
  expect(notice.mock.calls.length).toBe(rows.rows.filter(row=>row.heldJudgements>0).length);
  expect(String(notice.mock.calls[0]?.[0])).toContain("process 4242 (cargo build) as image lease, since 7 s");
 }finally{notice.mockRestore();}
});

test("a ports object without a wait keeps the immediate verdict",async()=>{
 const ports={kind:()=>"directory",entries:()=>3,mounted:()=>true,published:()=>true,held:async()=>true,geometry:()=>true,attach:async()=>true,healthy:async()=>true,detach:async()=>true,remove:()=>{},quarantine:async()=>true};
 expect(await retireDeadCompilerBirthV1("/x/p","/x/leases",control,declared,()=>true,ports as never)).toBe("held");
});

test("the refusal names the holder, its role, its age and the wait in both languages, or says that nobody can be named",()=>{
 const held=new HostCommitmentTargetRefusedV1("/x/p","held",{verdict:"held",holders:[holder,{pid:9,role:"lane-lock",seconds:3},{pid:11,role:"open-file"}],waitedMilliseconds:90000});
 expect(held.texts.en).toBe("The host commitment target /x/p is the leftover of an earlier birth that a live process still holds: process 4242 (cargo build) as image lease, since 7 s; process 9 as lane lock, since 3 s; process 11 as open file. It is retired once the holder ends; this birth waited 90 s for that.");
 expect(held.texts.de).toContain("Prozess 4242 (cargo build) als Abbild-Lease, seit 7 s; Prozess 9 als Bahnsperre, seit 3 s; Prozess 11 als offene Datei.");
 expect(held.texts.de).toContain("diese Geburt hat dafür 90 s gewartet");
 expect(new HostCommitmentTargetRefusedV1("/x/p","held").texts.en).toContain("a process that no lease registry, queue ticket, lane lock or open file names");
 expect(describeHostCommitmentHoldersV1("en",[])).toBe(HOST_COMMITMENT_HOLDERS_V1.none.en);
 expect(new HostCommitmentTargetRefusedV1("/x/p","mounted").texts.en).toContain("is still mounted");
});

test("the real observations name a live lane lock and a process with a file open, and nobody once they ended",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"holders-")));
 try{
  const locks=join(directory,"image","m","u","k");mkdirSync(locks,{recursive:true});
  const child=spawn("sleep",["30"]);
  writeFileSync(join(locks,"lane-a.lock"),JSON.stringify({pid:child.pid}));writeFileSync(join(locks,"lane-b.lock"),JSON.stringify({pid:2147483}));
  const named=compilerLeftoverHoldersV1(join(directory,"leases"),join(directory,"image"));
  expect(named.map(row=>[row.pid,row.role])).toEqual([[child.pid,"lane-lock"]]);
  if(spawnSync("lsof",["-v"]).error===undefined){
   const file=join(directory,"image","held.txt");writeFileSync(file,"x");
   const reader=spawn("tail",["-f",file]);
   await new Promise(done=>setTimeout(done,300));
   const third=spawnSync("lsof",["-t","+D",join(directory,"image")],{encoding:"utf8"}).stdout.split("\n").filter(Boolean).map(Number);
   expect(third).toContain(reader.pid!);
   expect(realHolderPortsV1.openFiles(join(directory,"image")).map(row=>row.pid)).toContain(reader.pid!);
   expect(compilerLeftoverHoldersV1(join(directory,"leases"),join(directory,"image")).map(row=>row.pid)).toContain(reader.pid!);
   reader.kill();
  }
  child.kill();await new Promise(done=>child.once("exit",done));
  expect(compilerLeftoverHoldersV1(join(directory,"leases"),join(directory,"image")).some(row=>row.role==="lane-lock")).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
