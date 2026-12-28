import {spawn,spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {AWAKE_POLICY_V1,awakeRecordErrorsV1,awakeRoundV1,judgeAwakeV1,keepAwakeV1,parseAwakeAssertionsV1,parseAwakeProcessesV1,parseAwakeScreenV1,planAwakeV1,systemAwakeHostV1,type AwakeHostV1,type AwakeProcessV1,type AwakeRecordV1} from "../🟦️.ts";
import cases from "./🧫️cases.json" with {type:"json"};

const until=async(condition:()=>boolean|Promise<boolean>,milliseconds=20_000):Promise<void>=>{const end=Date.now()+milliseconds;while(!await condition()){if(Date.now()>end)throw Error("timed out");await Bun.sleep(25);}};
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};

for(const row of cases.processes)test("processes: "+row.name,()=>expect(parseAwakeProcessesV1(row.text)).toEqual(row.expected));
for(const row of cases.assertions)test("assertions: "+row.name,()=>expect(parseAwakeAssertionsV1(row.text,row.pid)).toEqual(row.expected));
for(const row of cases.screen)test("screen: "+row.name,()=>expect(parseAwakeScreenV1(row.text)).toBe(row.expected));
for(const row of cases.plan)test("plan: "+row.name,()=>expect(planAwakeV1({processes:row.processes,holder:cases.holder,enabled:row.enabled})).toEqual(row.expected));
for(const row of cases.judge)test("judge: "+row.name,()=>expect(judgeAwakeV1(row.holder,row.held,cases.required)).toEqual(row.expected as ReturnType<typeof judgeAwakeV1>));
for(const row of cases.records)test("record: "+row.name,()=>expect(awakeRecordErrorsV1(row.record).length===0).toBe(row.valid));

test("the cases hold for the independent Python oracle",()=>{
 const run=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
});

function machine(){
 const table:AwakeProcessV1[]=[];let next=60;
 const host:AwakeHostV1={required:cases.required,command:AWAKE_POLICY_V1.platforms.darwin.holder,processes:async()=>[...table],start:command=>{table.push({pid:next,ageSeconds:0,command:command.join(" ")});return next++;},end:pid=>{const at=table.findIndex(row=>row.pid===pid);if(at>=0)table.splice(at,1);},assertions:async()=>cases.required,screenLocked:async()=>false};
 return {table,host,holders:()=>table.filter(row=>row.command===cases.holder).map(row=>row.pid)};
}

test("two agents that start a holder at the same time end with one",async()=>{
 const {host,holders}=machine(),input={enabled:true,settleMilliseconds:0};
 await Promise.all([awakeRoundV1(host,input),awakeRoundV1(host,input)]);
 expect(holders()).toEqual([60,61]);
 const views=await Promise.all([awakeRoundV1(host,input),awakeRoundV1(host,input)]);
 expect(holders()).toEqual([60]);expect(views.map(view=>[view.state,view.holder])).toEqual([["held",60],["held",60]]);
});

test("the holder is replaced before its time is over, and the next one runs before it ends",async()=>{
 const {table,host,holders}=machine(),input={enabled:true,settleMilliseconds:0},age=(pid:number,ageSeconds:number)=>{const at=table.findIndex(row=>row.pid===pid);table[at]={...table[at]!,ageSeconds};};
 await awakeRoundV1(host,input);age(60,AWAKE_POLICY_V1.renewSeconds);
 expect((await awakeRoundV1(host,input)).holder).toBe(61);expect(holders()).toEqual([60,61]);
 expect((await awakeRoundV1(host,input)).holder).toBe(61);expect(holders()).toEqual([61]);
});

test("without an implementation the state is unsupported, switched off it is disabled",async()=>{
 expect(systemAwakeHostV1("linux")).toBeUndefined();expect(systemAwakeHostV1("win32")).toBeUndefined();expect(systemAwakeHostV1("darwin")).toBeDefined();
 expect((await awakeRoundV1(undefined,{enabled:true})).state).toBe("unsupported");
 const {host,holders}=machine();await awakeRoundV1(host,{enabled:true,settleMilliseconds:0});
 expect((await awakeRoundV1(host,{enabled:false})).state).toBe("disabled");expect(holders()).toEqual([]);
});

test("the duty publishes its record, starts an ended holder again and leaves the holder running when the agent ends; the next agent carries on the time",async()=>{
 const root=mkdtempSync(join(tmpdir(),"awake-")),store=join(root,"store"),{host,holders}=machine(),stop=new AbortController(),lines:string[]=[];
 mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});
 const file=join(root,".cache","f",AWAKE_POLICY_V1.file),read=(path=file):AwakeRecordV1|undefined=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch{return undefined;}};
 try{
  const done=keepAwakeV1({root,environment:{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"g1-m01"},signal:stop.signal,write:line=>lines.push(line)},{host,intervalMilliseconds:20,settleMilliseconds:0});
  await until(()=>read(join(store,"v1","origins","g1-m01",AWAKE_POLICY_V1.file))?.state==="held");
  host.end(60);await until(()=>read()?.holder===61);
  expect(read()).toMatchObject({state:"held",starts:2,screenLocked:false});expect(awakeRecordErrorsV1(read())).toEqual([]);
  const since=read()!.sinceMs;
  stop.abort();await done;expect(holders()).toEqual([61]);
  const second=new AbortController(),after=keepAwakeV1({root,environment:{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"g1-m01"},signal:second.signal,write:line=>lines.push(line)},{host,intervalMilliseconds:20,settleMilliseconds:0});
  await until(()=>read()?.starts===0);second.abort();await after;
  expect(read()).toMatchObject({state:"held",holder:61,sinceMs:since});
  expect(lines.some(line=>line.includes("started the holder 61")&&line.includes("Halter 61"))).toBe(true);
 }finally{stop.abort();rmSync(root,{recursive:true,force:true});}
});

test("a failing round is said, the duty goes on and an unchanged state is said once, also without an origin",async()=>{
 const root=mkdtempSync(join(tmpdir(),"awake-")),{host}=machine(),stop=new AbortController(),lines:string[]=[];let failures=2,rounds=0;
 try{
  const done=keepAwakeV1({root,environment:{},signal:stop.signal,write:line=>lines.push(line)},{host:{...host,processes:async()=>{rounds++;if(failures-->0)throw Error("no table");return host.processes();}},intervalMilliseconds:10,settleMilliseconds:0});
  await until(()=>rounds>=6);stop.abort();await done;
  expect(lines.filter(line=>line.includes("awake: held")).length).toBe(1);
  expect(lines.filter(line=>line.includes("no table")).length).toBe(2);
 }finally{stop.abort();rmSync(root,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="darwin")("macOS: the real holder has every assertion, comes back when it is killed and ends when switched off",async()=>{
 const system=systemAwakeHostV1()!,host={...system,command:[...system.command.slice(0,-1),"1799"]},input={enabled:true};
 try{
  const first=await awakeRoundV1(host,input);expect(first).toMatchObject({state:"held",lacking:[]});
  expect((await awakeRoundV1(host,input)).holder).toBe(first.holder);
  process.kill(first.holder!,"SIGKILL");await until(()=>!alive(first.holder!));
  const second=await awakeRoundV1(host,input);expect(second.state).toBe("held");expect(second.holder).not.toBe(first.holder);
  expect((await awakeRoundV1(host,{enabled:false})).state).toBe("disabled");await until(()=>!alive(second.holder!));
 }finally{await awakeRoundV1(host,{enabled:false});}
},60_000);

test.skipIf(process.platform!=="darwin")("macOS: the real holder outlives an agent that is killed, and ends by itself when no agent comes back",async()=>{
 const module=JSON.stringify(join(import.meta.dir,"..","🟦️.ts")),code=`const {systemAwakeHostV1,awakeRoundV1}=await import(${module});const system=systemAwakeHostV1();console.log((await awakeRoundV1({...system,command:[...system.command.slice(0,-1),"12"]},{enabled:true})).holder);setInterval(()=>{},1000);`;
 const agent=spawn(process.execPath,["-e",code],{stdio:["ignore","pipe","inherit"]}),started=Date.now();let said="";agent.stdout.on("data",chunk=>{said+=String(chunk);});
 try{
  await until(()=>said.includes("\n"));const holder=Number(said);expect(holder).toBeGreaterThan(0);
  agent.kill("SIGKILL");await until(()=>agent.signalCode==="SIGKILL");
  await Bun.sleep(1_000);expect(alive(holder)).toBe(true);
  await until(()=>!alive(holder),30_000);expect(Date.now()-started).toBeGreaterThan(10_000);
 }finally{agent.kill("SIGKILL");}
},60_000);
