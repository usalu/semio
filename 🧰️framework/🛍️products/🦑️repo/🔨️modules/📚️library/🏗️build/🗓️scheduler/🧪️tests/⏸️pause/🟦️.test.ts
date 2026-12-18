import {expect,test} from "bun:test";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {decideLockV1,readLockHolderV1,writeLockHolderV1} from "../../🚦️queue/🟦️.ts";
import {decideSubmitV1,decideTickV1,emptySchedulerStateV1,replaySchedulerV1,SCHEDULER_POLICY_V1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️.json" with {type:"json"};

for(const row of fixture.cases)test(row.name,()=>{
 const policy={...SCHEDULER_POLICY_V1,heartbeatTimeoutMs:fixture.timeout},state=emptySchedulerStateV1(),ticket="verified";
 const request={id:ticket,agent:"test",workspace:"fixture",class:"plan",priority:"interactive",depth:0,key:ticket,estimate:{class:"plan",floorMegabytes:1,limitMegabytes:1},process:{pid:12345,start:"actual start"}} as const;
 const host={budgetMegabytes:4096,pauseFor:()=>row.pause};
 replaySchedulerV1(policy,decideSubmitV1(policy,state,request,fixture.lastSeen).events,state);
 replaySchedulerV1(policy,decideTickV1(policy,state,fixture.lastSeen,host),state);
 if(row.cancelled)replaySchedulerV1(policy,[{type:"cancelled",at:fixture.lastSeen+1,ticket}],state);
 expect(decideTickV1(policy,state,row.at,host).some(event=>event.type==="lost"||event.type==="completed")).toEqual(row.lost);
});

import {linkSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {publishWardenPauseV1,readWardenPauseV1,WARDEN_PAUSE_DIRECTORY_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⏸️pause/🟦️.ts";
import {wardenProcessStartV1,wardenProcessStoppedV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";

test.skipIf(process.platform==="win32")("pause authority binds a stopped original process, private inode and continuing owner",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-scheduler-pause-")),child=Bun.spawn(["/bin/sleep","30"]);
 try{
  const processV1=(pid:number)=>({pid,start:wardenProcessStartV1(pid)});
  const subject=processV1(child.pid),warden=processV1(process.pid),suspendedAtMs=Date.now()-1000;
  expect(subject.start).not.toEqual("");
  const record={version:1 as const,subject,warden,suspendedAtMs};
  const publish=(next:typeof record&{resumedAtMs?:number})=>publishWardenPauseV1(root,next,(file,text)=>writeFileSync(file,text,{mode:0o600}));
  const read=(id=subject)=>readWardenPauseV1(root,id,Date.now(),wardenProcessStartV1,wardenProcessStoppedV1);
  publish(record);
  expect(read()).toBeUndefined();
  process.kill(child.pid,"SIGSTOP");
  for(let tries=0;tries<20&&!wardenProcessStoppedV1(child.pid);tries++)await Bun.sleep(5);
  expect(read()).toBeUndefined();
  writeFileSync(join(root,"lock.json"),JSON.stringify(warden),{mode:0o600});
  expect(read()).toEqual(record);
  expect(read({...subject,start:"reused pid"})).toBeUndefined();
  publish({...record,warden:{...warden,start:"retired owner"}});
  expect(read()).toBeUndefined();
  const resumed={...record,resumedAtMs:Date.now()};
  publish(resumed);
  process.kill(child.pid,"SIGCONT");
  expect(read()).toEqual(resumed);
  const second={...record,suspendedAtMs:resumed.resumedAtMs};
  publish(second);
  process.kill(child.pid,"SIGSTOP");
  for(let tries=0;tries<20&&!wardenProcessStoppedV1(child.pid);tries++)await Bun.sleep(5);
  const history=[{suspendedAtMs,resumedAtMs:resumed.resumedAtMs}];
  expect(read()).toEqual({...second,history});
  const completed={...second,resumedAtMs:Date.now()};
  publish(completed);
  process.kill(child.pid,"SIGCONT");
  expect(read()).toEqual({...completed,history});
  const receipt=join(root,WARDEN_PAUSE_DIRECTORY_V1,child.pid+".json");
  writeFileSync(receipt,JSON.stringify({...completed,history:[{...history[0],resumedAtMs:second.suspendedAtMs+1}]}));
  expect(read()).toBeUndefined();
  publish(completed);
  linkSync(receipt,join(root,"duplicate"));
  expect(read()).toBeUndefined();
 }finally{child.kill("SIGKILL");await child.exited;rmSync(root,{recursive:true,force:true});}
});

for(const row of fixture.lock.cases)test(row.name,()=>{
 const holder={pid:12345,token:"verified",alive:true,since:fixture.lastSeen,heartbeat:fixture.lastSeen,operation:"heartbeat",command:"repo run prototype"};
 const input={now:row.at,silenceMs:fixture.lock.silence,locked:row.locked??false,position:1,holder,pause:row.pause};
 expect(decideLockV1(input).action).toEqual(row.action as "silent"|"wait"|"take");
});

test.skipIf(process.platform==="win32")("the store waits behind a deliberately paused kernel lock owner",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-paused-lock-")),sched=join(root,"scheduler"),wardenRoot=join(root,"warden");
 const key="SEMIO_HOST_CAPACITY_DIRECTORY",previous=process.env[key];
 process.env[key]=root;
 mkdirSync(sched);mkdirSync(wardenRoot);
 const args=JSON.stringify({
  physical:new URL("../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts",import.meta.url).href,
  queue:new URL("../../🚦️queue/🟦️.ts",import.meta.url).href,
  directory:sched,lockFile:schema.definitions.StoreProtocol.const.lock
 });
 const script=`
 const input=JSON.parse(process.argv[1]);
 const {preparePersistentPhysicalLockV1}=await import(input.physical);
 const {ownTokenV1,writeLockHolderV1}=await import(input.queue);
 const {join}=await import("node:path");
 const lock=preparePersistentPhysicalLockV1(join(input.directory,input.lockFile));
 if(!lock.tryLock("exclusive"))throw Error("fixture lock required");
 const at=Date.now();
 writeLockHolderV1(input.directory,{pid:process.pid,token:ownTokenV1(),operation:"heartbeat",command:"repo run prototype",since:at,heartbeat:at});
 process.stdout.write("ready");
 for await(const _ of Bun.stdin.stream())break;
 lock.close();`;
 const holder=Bun.spawn([process.execPath,"-e",script,args],{stdin:"pipe",stdout:"pipe",stderr:"inherit"});
 try{
  const reader=holder.stdout.getReader();
  expect(new TextDecoder().decode((await reader.read()).value)).toContain("ready");
  reader.releaseLock();
  const processV1=(pid:number)=>({pid,start:wardenProcessStartV1(pid)});
  const subject=processV1(holder.pid),warden=processV1(process.pid);
  writeFileSync(join(wardenRoot,"lock.json"),JSON.stringify(warden),{mode:0o600});
  await Bun.sleep(240);
  const receipt={version:1 as const,subject,warden,suspendedAtMs:Date.now()};
  const publish=(next:typeof receipt&{resumedAtMs?:number})=>publishWardenPauseV1(wardenRoot,next,(file,text)=>writeFileSync(file,text,{mode:0o600}));
  publish(receipt);
  process.kill(holder.pid,"SIGSTOP");
  for(let tries=0;tries<20&&!wardenProcessStoppedV1(holder.pid);tries++)await Bun.sleep(5);
  expect(wardenProcessStoppedV1(holder.pid)).toBe(true);
  const recorded=readLockHolderV1(sched);
  expect(recorded?.pid).toBe(holder.pid);
  writeLockHolderV1(sched,{pid:holder.pid,token:recorded!.token,operation:recorded!.operation,command:recorded!.command,since:recorded!.since,heartbeat:receipt.suspendedAtMs});
  let observed!:()=>void;
  const waited=new Promise<void>(resolve=>{observed=resolve;});
  const store=createFileSchedulerStoreV1(sched,{...SCHEDULER_POLICY_V1,heartbeatTimeoutMs:400},{host:()=>({budgetMegabytes:4096}),onWait:observed});
  await Bun.sleep(240);
  const waiting=store.transact(()=>({events:[],result:"owned"}));
  expect(await Promise.race([waited.then(()=>"waiting"),waiting.then(value=>`resolved: ${value}`,error=>`rejected: ${error}`)])).toBe("waiting");
  publish({...receipt,resumedAtMs:Date.now()});
  process.kill(holder.pid,"SIGCONT");
  holder.stdin.write("finish");holder.stdin.end();
  expect(await waiting).toBe("owned");
  expect(await holder.exited).toBe(0);
 }finally{
  holder.kill("SIGKILL");await holder.exited;
  if(previous===undefined)delete process.env[key];else process.env[key]=previous;
  rmSync(root,{recursive:true,force:true});
 }
});
