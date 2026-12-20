/** ⚖️ Contract: the silence limit of a starting graph service grows with the load per core (bounded), and the processor time of its process tree counts as progress; vectors in `🔣️vectors.json`, checked against an independent oracle (a Python reader of the same table text).
 * @see ../../🚪️client/🛰️plan/⚖️stall-load/🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cpuTimeMillisecondsV1,createCpuProgressV1,readTreeCpuMillisecondsV1,STALL_LOAD_POLICY_V1,stallLimitMillisecondsV1,startLoadPerCoreV1,treeCpuMillisecondsV1} from "../../🚪️client/🛰️plan/⚖️stall-load/🟨️.mjs";
import {connectHostV1,createStartProgressV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import vectors from "./🔣️vectors.json" with {type:"json"};

const oracle=(text:string,root:number):number|null=>{
 const program="import sys,re\nrows={}\nkids={}\nfor line in sys.stdin.read().splitlines():\n m=re.match(r'^\\s*(\\d+)\\s+(\\d+)\\s+(?:(\\d+)-)?(?:(\\d+):)?(\\d+):(\\d+(?:\\.\\d+)?)\\s*$',line)\n if not m: continue\n p,q=int(m[1]),int(m[2])\n rows[p]=(((int(m[3] or 0)*24+int(m[4] or 0))*60+int(m[5]))*60+float(m[6]))\n kids.setdefault(q,[]).append(p)\nroot=int(sys.argv[1])\nif root not in rows: print('null'); sys.exit()\ntotal=0.0\nstack=[root]\nwhile stack:\n n=stack.pop()\n total+=rows[n]\n stack+=kids.get(n,[])\nprint(round(total*1000))";
 const run=spawnSync("python3",["-I","-c",program,String(root)],{input:text,encoding:"utf8"});
 return run.stdout.trim()==="null"?null:Number(run.stdout.trim());
};

test("the stall limit follows the vectors and the bound of the policy",()=>{
 for(const row of vectors.limits)expect(stallLimitMillisecondsV1(row.baseMilliseconds,row.loadPerCore as number),row.name).toBe(row.limitMilliseconds);
 for(const base of [1,100,120000])for(const load of [0,0.5,1,2,7.3,100])expect(stallLimitMillisecondsV1(base,load)).toBeGreaterThanOrEqual(base);
 expect(stallLimitMillisecondsV1(120000,1e9)).toBe(STALL_LOAD_POLICY_V1.maximumMilliseconds);
});

test("the load per core is the one-minute load over the cores and zero without a load",()=>{
 expect(startLoadPerCoreV1([80,0,0],10)).toBe(8);
 expect(startLoadPerCoreV1([0,0,0],10)).toBe(0);
 expect(startLoadPerCoreV1([Number.NaN,0,0],10)).toBe(0);
 expect(startLoadPerCoreV1([5,0,0],0)).toBe(5);
});

test("the processor time of a tree agrees with the vectors and the independent oracle",async()=>{
 for(const row of vectors.tables){
  if(row.platform!=="win32")expect(treeCpuMillisecondsV1(row.text,row.root),row.name).toBe(row.milliseconds);
  if(row.platform!=="win32")expect(oracle(row.text,row.root),row.name).toBe(row.milliseconds);
  expect(await readTreeCpuMillisecondsV1(row.root,{platform:row.platform,run:async()=>row.text}),row.name).toBe(row.milliseconds);
 }
 expect(cpuTimeMillisecondsV1("1:27.57")).toBe(87570);
 expect(cpuTimeMillisecondsV1("1-00:00:01")).toBe(86401000);
 expect(cpuTimeMillisecondsV1("soon")).toBeNull();
 expect(await readTreeCpuMillisecondsV1(5,{platform:"darwin",run:async()=>{throw Error("no ps");}})).toBeNull();
});

test("the watch says yes once per bound of processor time, starts again with a new pid and never waits for the table",async()=>{
 let clock=0,spent=1000,pid:number|undefined=7,reads=0;
 const watch=createCpuProgressV1({pid:()=>pid,read:async()=>{reads++;return spent;},now:()=>clock}),settle=()=>new Promise(done=>setTimeout(done,0));
 expect(watch()).toBe(false);await settle();
 clock+=10000;spent+=100;expect(watch()).toBe(false);await settle();
 clock+=10000;spent+=1400;expect(watch()).toBe(false);await settle();
 expect(watch()).toBe(true);expect(watch()).toBe(false);
 clock+=5000;await settle();expect(reads).toBe(3);expect(watch()).toBe(false);
 clock+=5000;spent+=5000;expect(watch()).toBe(false);await settle();expect(watch()).toBe(true);
 pid=8;clock+=10000;spent=0;expect(watch()).toBe(false);await settle();
 pid=undefined;expect(watch()).toBe(false);
});

test("a starting service whose process tree spends processor time is not stalled while a parked one is, and the limit follows the load",async()=>{
 const base=mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","sl-")),environment=process.platform==="win32"?{LOCALAPPDATA:base}:{XDG_RUNTIME_DIR:base,TMPDIR:base};
 const stallLoad={...STALL_LOAD_POLICY_V1,cpuProbeMilliseconds:20},policy={startStallMilliseconds:300,startCeilingMilliseconds:2500,startTimeoutMilliseconds:20000,startPollMilliseconds:10,startLivenessMilliseconds:10};
 const attempt=(name:string,options:Record<string,unknown>)=>connectHostV1({implementation:name.padEnd(64,"0"),environment,platform:process.platform==="win32"?"win32":"linux",languages:["en"],spawnService:async()=>({pid:4242,alive:()=>true}),policy,stallLoad,...options}).then(()=>undefined,(error:any)=>error);
 try{
  let spent=0;
  const busy=await attempt("busy",{loadPerCore:()=>0,treeCpu:async()=>(spent+=2000)});
  expect(busy.startup.mode).toBe("live-ceiling");
  const parked=await attempt("parked",{loadPerCore:()=>0,treeCpu:async()=>5});
  expect(parked.startup.mode).toBe("phase-stall");expect(parked.startup.limitMilliseconds).toBe(300);
  const loaded=await attempt("loaded",{loadPerCore:()=>2,treeCpu:async()=>5});
  expect(loaded.startup.mode).toBe("phase-stall");expect(loaded.startup.limitMilliseconds).toBe(600);
  const crowded=await attempt("crowded",{loadPerCore:()=>10,treeCpu:async()=>5});
  expect(crowded.startup.mode).toBe("live-ceiling");
 }finally{rmSync(base,{recursive:true,force:true});}
},30000);

test("a counted report of the source capture is progress while a stage heartbeat of the same stage is not",()=>{
 const base=mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","sl-")),path=join(base,"host.log");
 try{
  writeFileSync(path,"");
  const moved=createStartProgressV1(path,0),row=(count:number)=>JSON.stringify({owner:"repository:build",command:"build:implementation-source",stage:"running",activity:{resource:"source:implementation-closure:"+count,mode:"shared",elapsedMs:count*7}});
  const heartbeat=JSON.stringify({owner:"repository:build",command:"build:implementation-source",stage:"running"});
  appendFileSync(path,"[script] "+row(16)+"\n");expect(moved()).toBe(true);
  appendFileSync(path,"[script] "+heartbeat+"\n[repository:command] still running after 40 s\n");expect(moved()).toBe(false);
  appendFileSync(path,"[script] "+row(32)+"\n");expect(moved()).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
