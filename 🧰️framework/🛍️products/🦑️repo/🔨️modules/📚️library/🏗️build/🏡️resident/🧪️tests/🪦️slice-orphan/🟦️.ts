/** 🪦️ Contract: a slice load never outlives the pool that would read its answer. A worker leads its own process group, so no signal to a killed service reaches it: it ends itself and everything it started when the channel to its pool closes, and every finished load of any live pool on the machine reaps what the loads of a dead service left behind (a held, stopped worker cannot see its channel close), not only the pool that starts after it.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs `endWithPoolV1`
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs `createSlicePoolV1`
 * @see ./🐍️.py */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{fork,spawnSync}from"node:child_process";
import{EventEmitter}from"node:events";
import{fileURLToPath}from"node:url";
import fixture from"./🔣️.json" with{type:"json"};
import{createSlicePoolV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import{createReaperV1,listProcessesV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🧹️reap/🟨️.mjs";
import{processPidExistsV1}from"../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟨️.mjs";

const child=fileURLToPath(new URL("./👷️child.ts",import.meta.url)),sleep=(milliseconds:number)=>new Promise(resolve=>setTimeout(resolve,milliseconds));
const listed=(pid:number)=>process.platform==="win32"?processPidExistsV1(pid):spawnSync("ps",["-p",String(pid),"-o","pid="],{encoding:"utf8"}).stdout.trim()===String(pid);
const alive=(pid:number)=>processPidExistsV1(pid);
const oracle=()=>JSON.parse(spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"}).stdout) as {creation:number[];end:number[]};

for(const scenario of fixture.tether.scenarios)test(process.platform==="win32"?`closing IPC leaves the worker tree ${scenario.gone?"gone":"alive"}`:scenario.id,async()=>{
 const pool=fork(child,[],{execPath:process.execPath,env:{...process.env,TEST_TETHER_ROLE:"pool",TEST_TETHER:scenario.tether?"on":"off"},stdio:["ignore","ignore","pipe","ipc"]});
 const ready=await new Promise<{worker:number;descendant:number}>((resolve,reject)=>{pool.on("message",(message:any)=>{if(message?.type==="ready")resolve(message);});pool.once("exit",code=>reject(Error("pool ended early: "+code)));});
 const pids=[ready.worker,ready.descendant];
 try{
  expect(pids.filter(alive)).toEqual(pids);expect(pids.filter(listed)).toEqual(pids);
  if(process.platform==="win32")pool.send("disconnect-worker");
  else{
   const gone=new Promise(resolve=>pool.once("exit",resolve));
   pool.kill("SIGKILL");await gone;
  }
  const until=Date.now()+(scenario.gone?fixture.tether.boundMilliseconds:fixture.tether.orphanObserveMilliseconds);
  let living=pids.filter(alive);
  while(Date.now()<until&&(scenario.gone?living.length>0:true)){await sleep(fixture.tether.pollMilliseconds);living=pids.filter(alive);}
  expect(living).toEqual(scenario.gone?[]:pids);
  expect(pids.filter(listed)).toEqual(living);
 }finally{
  if(pool.exitCode===null&&pool.signalCode===null)pool.kill("SIGKILL");
  for(const pid of pids)for(const target of[-pid,pid])try{process.kill(target,"SIGKILL");}catch{}
 }
},15000);

test("a finished load reaps the processes the loads of a dead service left behind, except a service started under them",async()=>{
 expect(processPidExistsV1(fixture.sweep.deadService)).toBe(false);
 const rows=fixture.sweep.table.map(({phase,token,service,...row})=>({phase,row:{...row,...token===undefined?{}:{token:token.replace("{self}",String(process.pid))},...service===true?{service:true as const}:{}}}));
 let phase:"before"|"after"="before";
 const signalled=new Set<number>(),seen={creation:[] as number[],end:[] as number[]};
 const reaper=createReaperV1({list:()=>rows.filter(entry=>(phase==="after"||entry.phase==="before")&&!signalled.has(entry.row.pid)).map(entry=>entry.row),send:(pid:number)=>{signalled.add(pid);(phase==="before"?seen.creation:seen.end).push(pid);},alive:()=>false,graceMilliseconds:0});
 let started:EventEmitter|undefined;
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused"),maximum:1,hostMegabytes:8192,pressure:()=>({sample:()=>({tripped:false})}),reaper,createWorker:()=>(started=Object.assign(new EventEmitter(),{terminate:async()=>undefined}))} as never);
 try{
  expect(seen.creation.sort((a,b)=>a-b)).toEqual(oracle().creation);
  phase="after";
  const load=pool.run({root:"/orphan"});
  while(started===undefined)await sleep(5);
  started.emit("message",{type:"done",graph:{}});await load;
  const until=Date.now()+fixture.sweep.boundMilliseconds;
  while(Date.now()<until&&seen.end.length<oracle().end.length)await sleep(fixture.tether.pollMilliseconds);
  expect(seen.end.sort((a,b)=>a-b)).toEqual(oracle().end);
 }finally{await pool.close();}
},15000);

test("Windows slice cleanup reads process and parent pairs from the native snapshot",()=>{
 const db=new Database(":memory:");
 try{
  const parents=db.query<{pid:number;ppid:number},[string]>(`select json_extract(value, '$.pid') pid,
    json_extract(value, '$.ppid') ppid from json_each(?1) order by key`).all(JSON.stringify(fixture.sweep.table));
  const rows=listProcessesV1("win32",read=>read({entries:()=>fixture.sweep.table.map(row=>({pid:row.pid,parent:row.ppid,name:"fixture.exe"})),detail:()=>undefined}));
  expect(rows).toEqual(parents);
 }finally{db.close();}
});

test.skipIf(process.platform!=="win32")("Windows native process parent agrees with the independent CIM listing",()=>{
 const shell=listProcessesV1("win32",()=>null).find(row=>row.pid===process.pid);
 const native=listProcessesV1().find(row=>row.pid===process.pid);
 expect(shell).toEqual({pid:process.pid,ppid:process.ppid});
 expect(native).toEqual(shell);
},15000);
