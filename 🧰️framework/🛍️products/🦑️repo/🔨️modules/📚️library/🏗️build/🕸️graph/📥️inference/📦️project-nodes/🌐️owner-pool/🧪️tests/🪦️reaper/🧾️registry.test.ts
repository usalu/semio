/** 🧾️ Contract: the registry of the pool's children loses the rows that certainly name no child any more, and keeps every row that might; the second look asks for none of the lost ones.
 * @see ../../🪦️reaper/🟦️.ts
 * @see ./🧾️registry.json */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{ownerPoolProcessStartV1,reapOwnerPoolOrphansV1}from"../../🪦️reaper/🟦️.ts";
import rows from"./🧾️registry.json"with{type:"json"};

const within=async(body:(registry:string,kept:string)=>Promise<void>)=>{const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pool-registry-")),registry=join(root,"children");mkdirSync(registry);try{await body(registry,join(root,"waves"));}finally{rmSync(root,{recursive:true,force:true});}};
const PID=700001,PARENT=700002;

for(const row of rows)test(row.id,()=>within(async(registry,kept)=>{
 writeFileSync(join(registry,PID+".json"),JSON.stringify({pid:PID,startTime:row.row,parentPid:PARENT,parentStart:"P"}));
 let living=row.alive,asked=0;const ended:number[]=[];
 const look=()=>reapOwnerPoolOrphansV1({kept,registry,own:new Set(row.own===true?[PID]:[]),self:1,alive:pid=>pid===PARENT?row.parent===true:living,startOf:pid=>{if(pid===PARENT)return"P";asked++;return row.start??undefined;},end:pid=>{ended.push(pid);living=false;},waitMilliseconds:200,pause:async()=>{}});
 await look();expect([existsSync(join(registry,PID+".json")),ended]).toEqual([row.left,row.ended?[PID]:[]]);
 const before=asked;await look();if(!row.left)expect(asked).toBe(before);
}));

test("a new child that got the same number meanwhile keeps its row",()=>within(async(registry,kept)=>{
 const file=join(registry,PID+".json"),row=(startTime:string)=>writeFileSync(file,JSON.stringify({pid:PID,startTime,parentPid:PARENT,parentStart:"P"}));row("A");
 await reapOwnerPoolOrphansV1({kept,registry,own:new Set(),self:1,alive:()=>true,startOf:pid=>{if(pid===PARENT)return"P";row("B");return"B";},end:()=>{throw Error("nobody is ended here");}});
 expect(JSON.parse(readFileSync(file,"utf8")).startTime).toBe("B");
}));

test("with the real process table: the row of an ended program and of a reused number go, the one of a running program stays",()=>{
 if(process.platform==="win32")return;
 return within(async(registry,kept)=>{
  const ended=spawnSync("true").pid!,start=ownerPoolProcessStartV1(process.pid)!,row=(pid:number,startTime:string,parentPid:number)=>writeFileSync(join(registry,pid+".json"),JSON.stringify({pid,startTime,parentPid,parentStart:ownerPoolProcessStartV1(parentPid)}));
  const look=()=>reapOwnerPoolOrphansV1({kept,registry,own:new Set(),self:1,end:()=>{throw Error("nobody is ended here");}});
  row(ended,"Tue Nov 17 13:06:47 2026",process.pid);row(process.pid,"Tue Nov 17 13:06:47 2026",process.pid);await look();
  expect([existsSync(join(registry,ended+".json")),existsSync(join(registry,process.pid+".json"))]).toEqual([false,false]);
  row(process.pid,start,process.pid);await look();expect(existsSync(join(registry,process.pid+".json"))).toBe(true);
 });
});
