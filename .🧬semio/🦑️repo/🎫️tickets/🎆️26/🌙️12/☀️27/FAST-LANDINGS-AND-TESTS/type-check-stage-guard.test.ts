/** 🚦️ Law of the guard of `type-check-stage.ts`, on an invented folder: quiet, then one at a time, then memory; a lock of a gone process is free; an interrupt frees it. Run: node --test type-check-stage-guard.test.ts */
import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {test} from "node:test";
import {asksV1,bookedMegabytesV1,keepPeakV1,neededMegabytesV1,TYPE_CHECK_PEAKS_V1,givesWayV1,grantedMegabytesV1,holdTypeCheckV1,insideHubSlotV1,listedRankV1,processStartV1,ticketV1,TYPE_CHECK_LOCK_V1,TYPE_CHECK_WAITING_V1} from "./type-check-stage-guard.ts";

const folder=()=>mkdtempSync(join(tmpdir(),"type-check-guard-"));
const ports=(at:string,said:string[],environment:Record<string,string>={},tick:()=>void=()=>{})=>({folder:at,environment,say:(line:string)=>{said.push(line);},sleep:async()=>{tick();}});
const lock=(at:string)=>join(at,TYPE_CHECK_LOCK_V1);

test("a grant counts only with its plan and by its size",()=>{
 const plan=(memoryMegabytes:number,id="g")=>({SEMIO_HOST_CAPACITY_GRANT:"g",SEMIO_HOST_CAPACITY_PLAN:JSON.stringify({id,memoryMegabytes})});
 assert.deepEqual([grantedMegabytesV1({}),grantedMegabytesV1(plan(5120)),grantedMegabytesV1(plan(700)),grantedMegabytesV1(plan(9000,"other")),grantedMegabytesV1({SEMIO_HOST_CAPACITY_GRANT:"g",SEMIO_HOST_CAPACITY_PLAN:"{"})],[0,5120,700,0,0]);
});

test("a quiet hub is waited out with one line, unless the run was allowed into it",async()=>{
 const at=folder(),said:string[]=[];
 try{
  writeFileSync(join(at,"hub-quiet"),"");
  let ticks=0;
  (await holdTypeCheckV1(ports(at,said,{},()=>{if(++ticks===3)rmSync(join(at,"hub-quiet"));}),join(at,"hub-quiet")))();
  assert.equal(ticks,3);assert.equal(said.length,1);assert.match(said[0]!,/quiet/);
  writeFileSync(join(at,"hub-quiet"),"");
  (await holdTypeCheckV1(ports(at,said,{HUB_SLOT_QUIET_OK:"1"},()=>assert.fail("must not wait")),join(at,"hub-quiet")))();
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("a second check waits for the first with one line naming it, and starts when it ends",async()=>{
 const at=folder(),said:string[]=[];
 try{
  const first=await holdTypeCheckV1(ports(at,[]),join(at,"q"));
  let ticks=0;
  const second=await holdTypeCheckV1({...ports(at,said,{},()=>{if(++ticks===4)first();}),pid:process.ppid},join(at,"q"));
  assert.equal(ticks,4);assert.equal(said.length,1);assert.match(said[0]!,new RegExp("another type check runs, pid "+process.pid+", since "));
  assert.equal(JSON.parse(readFileSync(lock(at),"utf8")).pid,process.ppid);
  second();assert.equal(existsSync(lock(at)),false);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("the lock of a gone process, or of a reused process number, is free",async()=>{
 const at=folder();
 try{
  for(const stale of [{pid:2**22-7,started:"then",since:"then"},{pid:process.pid,started:"not my start",since:"then"}]){
   writeFileSync(lock(at),JSON.stringify(stale));
   const release=await holdTypeCheckV1({...ports(at,[],{},()=>assert.fail("must not wait")),pid:process.ppid},join(at,"q"));
   assert.deepEqual([JSON.parse(readFileSync(lock(at),"utf8")).pid,JSON.parse(readFileSync(lock(at),"utf8")).started],[process.ppid,processStartV1(process.ppid)]);
   release();
  }
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("the run it started under a grant keeps the lock of its starter",async()=>{
 const at=folder();
 try{
  const starter=await holdTypeCheckV1(ports(at,[]),join(at,"q"));
  const inner=await holdTypeCheckV1(ports(at,[],{TYPE_CHECK_STAGE_LOCK:String(process.pid)},()=>assert.fail("must not wait")),join(at,"q"));
  inner();assert.equal(existsSync(lock(at)),true);
  starter();assert.equal(existsSync(lock(at)),false);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("an interrupt frees the lock",async()=>{
 const at=folder();
 try{
  const script=`import {holdTypeCheckV1} from ${JSON.stringify(join(import.meta.dirname,"type-check-stage-guard.ts"))};await holdTypeCheckV1({folder:${JSON.stringify(at)},environment:{},say:()=>{},sleep:async()=>{}},${JSON.stringify(join(at,"q"))});console.log("held");setInterval(()=>{},1000);`;
  const child=spawn(process.execPath,["--input-type=module-typescript","-e",script],{stdio:["ignore","pipe","inherit"]});
  await new Promise(done=>child.stdout.once("data",done));
  assert.equal(existsSync(lock(at)),true);
  const ended=new Promise(done=>child.once("exit",done));child.kill("SIGINT");await ended;
  assert.equal(existsSync(lock(at)),false);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("the one that came first goes first, a gone one is passed over, and nobody is left in the line",async()=>{
 const at=folder(),line=join(at,TYPE_CHECK_WAITING_V1),order:string[]=[];
 try{
  const first=await holdTypeCheckV1(ports(at,[]),join(at,"q"));
  mkdirSync(line,{recursive:true});
  writeFileSync(join(line,"000000000000001-0-1.json"),JSON.stringify({pid:2**22-7,started:"then",since:"then"}));
  const wait=(name:string,pid:number)=>holdTypeCheckV1({folder:at,environment:{},say:()=>{},sleep:()=>new Promise(done=>setTimeout(done,name==="early"?40:5)),pid},join(at,"q")).then(release=>{order.push(name);release();});
  const early=wait("early",process.ppid);
  await new Promise(done=>setTimeout(done,20));
  const late=wait("late",process.pid);
  await new Promise(done=>setTimeout(done,60));
  first();await Promise.all([early,late]);
  assert.deepEqual(order,["early","late"]);assert.deepEqual(readdirSync(line),[]);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("a waiting one ends at once on SIGTERM, also when its starter ignored the signal, and leaves the line",async()=>{
 const at=folder();
 try{
  const release=await holdTypeCheckV1(ports(at,[]),join(at,"q"));
  const script=`import {holdTypeCheckV1} from ${JSON.stringify(join(import.meta.dirname,"type-check-stage-guard.ts"))};await holdTypeCheckV1({folder:${JSON.stringify(at)},environment:{},say:line=>console.log(line),sleep:milliseconds=>new Promise(done=>setTimeout(done,milliseconds))},${JSON.stringify(join(at,"q"))});`;
  const child=spawn("sh",["-c",'trap "" TERM; exec "$0" --input-type=module-typescript -e "$1"',process.execPath,script],{stdio:["ignore","pipe","inherit"]});
  await new Promise(done=>child.stdout.once("data",done));
  assert.equal(readdirSync(join(at,TYPE_CHECK_WAITING_V1)).length,1);
  const ended=new Promise(done=>child.once("exit",code=>done(code)));child.kill("SIGTERM");
  assert.equal(await ended,130);assert.deepEqual(readdirSync(join(at,TYPE_CHECK_WAITING_V1)),[]);release();
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("a check inside a hub slot goes before one that came earlier, but never before the running one",async()=>{
 const at=folder(),order:string[]=[];
 try{
  const first=await holdTypeCheckV1(ports(at,[]),join(at,"q"));
  const wait=(name:string,pid:number,slot:boolean)=>holdTypeCheckV1({folder:at,environment:{},say:()=>{},sleep:()=>new Promise(done=>setTimeout(done,slot?40:5)),pid,slot},join(at,"q")).then(release=>{order.push(name);release();});
  const plain=wait("plain",process.pid,false);
  await new Promise(done=>setTimeout(done,20));
  const slot=wait("slot",process.ppid,true);
  await new Promise(done=>setTimeout(done,60));
  assert.deepEqual(order,[]);first();await Promise.all([plain,slot]);
  assert.deepEqual(order,["slot","plain"]);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("inside a slot is a process below the holder; a free slot, another holder and a broken file are not",()=>{
 const at=folder();
 try{
  assert.equal(insideHubSlotV1(at),false);
  writeFileSync(join(at,"slot-0"),"");writeFileSync(join(at,"slot-1"),JSON.stringify({pid:2**22-7}));
  assert.equal(insideHubSlotV1(at),false);
  writeFileSync(join(at,"slot-2"),JSON.stringify({pid:process.ppid}));
  assert.equal(insideHubSlotV1(at),true);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("the short list ranks a check only when all its stages are in it",()=>{
 const at=folder(),list=join(at,"first.json");
 try{
  assert.equal(listedRankV1(list,["a-stage"]),undefined);
  writeFileSync(list,JSON.stringify(["a-stage","b-stage"]));
  assert.deepEqual([["a-stage"],["/x/b-stage/"],["a-stage","b-stage"],["a-stage","c-stage"],[]].map(stages=>listedRankV1(list,stages)),[1,2,2,undefined,undefined]);
  writeFileSync(list,"{");assert.equal(listedRankV1(list,["a-stage"]),undefined);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("listed ones go first in the order of the list, then a hub slot, then the others",async()=>{
 const at=folder(),order:string[]=[];
 try{
  const first=await holdTypeCheckV1(ports(at,[]),join(at,"q")),others=[spawn("sleep",["30"]),spawn("sleep",["30"])];
  const wait=(name:string,pid:number,more:{rank?:number;slot?:boolean})=>holdTypeCheckV1({folder:at,environment:{},say:()=>{},sleep:()=>new Promise(done=>setTimeout(done,5)),pid,...more},join(at,"q")).then(release=>{order.push(name);release();});
  const all=[wait("other",process.pid,{}),wait("slot",process.ppid,{slot:true}),wait("second",others[0]!.pid!,{rank:2}),wait("first",others[1]!.pid!,{rank:1,slot:true})];
  await new Promise(done=>setTimeout(done,150));first();await Promise.all(all);for(const child of others)child.kill();
  assert.deepEqual(order,["first","second","slot","other"]);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("more than 100 scripts in all book more memory; data files, Rust and Python count nothing, an unreadable stage counts as small",()=>{
 const at=folder(),stage=(name:string,files:number,ending=".ts")=>{mkdirSync(join(at,name));writeFileSync(join(at,name,"stage.json"),JSON.stringify({bases:Object.fromEntries(Array.from({length:files},(_,index)=>["f"+index+ending,null]))}));return join(at,name);};
 try{
  const small=stage("small",60),half=stage("half",50),large=stage("large",101),data=["🔣️.json","🦀️.rs","🐍️.py",".tsv"].map((ending,at)=>stage("data"+at,300,ending));
  assert.deepEqual([[small],[small,half],[large],[join(at,"none")],[],data,[stage("react",101,".tsx")]].map(bookedMegabytesV1),[5120,7168,7168,3584,3584,3584,7168]);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("whoever the landings let go first goes after the short list and before a hub slot",()=>{
 const name=(rank:number|undefined,slot:boolean,first:boolean)=>ticketV1({rank,slot,environment:first?{HUB_SLOT_FIRST:"1"}:{}},7,1_800_000_000_000);
 const order=[name(2,false,false),name(undefined,false,true),name(undefined,true,false),name(undefined,false,false)];
 assert.deepEqual([...order].sort(),order);
});

test("a holder without its memory gives way to one that goes before it, to nobody else, and never once it has the memory",async()=>{
 const at=folder();
 try{
  const mine=ticketV1({rank:undefined,slot:false,environment:{}},process.pid),release=await holdTypeCheckV1({...ports(at,[]),ticket:mine},join(at,"q")),wait=(ticket:string,pid=process.ppid)=>writeFileSync(join(at,TYPE_CHECK_WAITING_V1,ticket),JSON.stringify({pid,started:processStartV1(pid),since:"now"}));
  const late=ticketV1({rank:undefined,slot:false,environment:{}},process.ppid,Date.now()+5000),first=ticketV1({rank:undefined,slot:false,environment:{HUB_SLOT_FIRST:"1"}},process.ppid);
  asksV1(at,process.pid,mine);assert.equal(givesWayV1(at,process.pid),undefined);
  wait(late);assert.equal(givesWayV1(at,process.pid),undefined);
  wait(first);assert.equal(givesWayV1(at,process.pid)?.pid,process.ppid);assert.equal(givesWayV1(at,process.ppid),undefined);
  asksV1(at,process.pid);assert.equal(givesWayV1(at,process.pid),undefined);
  release();
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("end to end: the first one waits for memory, one with precedence comes and runs before it, then the first one runs too, each once",{skip:process.platform==="win32"},async()=>{
 const home=folder(),bin=join(home,"bin"),log=join(home,"log"),memory=join(home,"memory");
 try{
  mkdirSync(bin,{recursive:true});writeFileSync(log,"");
  writeFileSync(join(bin,"repo"),`#!/bin/sh\nshift 3\nwhile [ ! -e "${memory}" ]; do sleep 0.1; done\nexport SEMIO_HOST_CAPACITY_GRANT=g SEMIO_HOST_CAPACITY_PLAN='{"id":"g","memoryMegabytes":5120}'\nexec "$@"\n`,{mode:0o755});
  const script=join(home,"check.ts");writeFileSync(script,`import {appendFileSync} from "node:fs";\nimport {enterTypeCheckV1} from ${JSON.stringify(join(import.meta.dirname,"type-check-stage-guard.ts"))};\nawait enterTypeCheckV1(${JSON.stringify(script)},process.argv.slice(2),${JSON.stringify(home)});\nappendFileSync(${JSON.stringify(log)},process.argv[2]+"\\n");\nprocess.exit(0);\n`);
  const env={PATH:`${bin}:${process.env.PATH}`,HOME:home,TMPDIR:process.env.TMPDIR??"/tmp"},run=(name:string,more:Record<string,string>={})=>{const child=spawn(process.execPath,[script,name],{env:{...env,...more},stdio:["ignore","pipe","pipe"]});let out="";child.stdout.on("data",piece=>{out+=piece;});child.stderr.on("data",piece=>{out+=piece;});return {out:()=>out,end:new Promise<number|null>(done=>child.once("exit",done))};};
  const until=async(what:()=>boolean)=>{for(let at=0;at<600&&!what();at++)await new Promise(done=>setTimeout(done,50));assert.ok(what());};
  const plain=run("plain");await until(()=>plain.out().includes("starting again"));
  const urgent=run("urgent",{HUB_SLOT_FIRST:"1"});await until(()=>plain.out().includes("gives its place"));await until(()=>urgent.out().includes("starting again"));
  assert.equal(readFileSync(log,"utf8"),"");writeFileSync(memory,"");
  assert.deepEqual([await urgent.end,await plain.end],[0,0],plain.out()+urgent.out());
  assert.equal(readFileSync(log,"utf8"),"urgent\nplain\n");assert.equal(existsSync(join(home,".local/share/semio",TYPE_CHECK_LOCK_V1)),false);
 }finally{rmSync(home,{recursive:true,force:true});}
});

test("a measured peak is booked with a margin next time, for the same set in any order, until the set has grown by more than a fifth",()=>{
 const at=folder(),file=join(at,TYPE_CHECK_PEAKS_V1),stage=(name:string,scripts:number)=>{mkdirSync(join(at,name),{recursive:true});writeFileSync(join(at,name,"stage.json"),JSON.stringify({bases:Object.fromEntries(Array.from({length:scripts},(_,index)=>["f"+index+".ts",null]))}));return join(at,name);};
 try{
  const one=stage("one",40),two=stage("two",20);
  assert.equal(neededMegabytesV1(file,[one,two]),5120);
  keepPeakV1(file,[one,two],2277);assert.equal(neededMegabytesV1(file,[two,one+"/"]),3712);assert.equal(neededMegabytesV1(file,[one]),5120);
  keepPeakV1(file,[one,two],300);assert.equal(neededMegabytesV1(file,[one,two]),1536);
  keepPeakV1(file,[one,two],6500);assert.equal(neededMegabytesV1(file,[one,two]),7168);
  keepPeakV1(file,[one,two],2277);stage("two",40);assert.equal(neededMegabytesV1(file,[one,two]),5120);
  writeFileSync(file,"{torn");assert.equal(neededMegabytesV1(file,[one]),5120);
 }finally{rmSync(at,{recursive:true,force:true});}
});

test("end to end: a run stopped for memory is repeated once with the most, and a real answer is never repeated",{skip:process.platform==="win32"},async()=>{
 const home=folder(),bin=join(home,"bin"),log=join(home,"log");
 try{
  mkdirSync(bin,{recursive:true});writeFileSync(log,"");
  writeFileSync(join(bin,"repo"),`#!/bin/sh\nm="\${3#--memory=}"; echo "$m" >> "${log}"\n[ "$m" -lt 7168 ] && [ "$STOPS" = 1 ] && exit 143\nshift 4\nexport SEMIO_HOST_CAPACITY_GRANT=g SEMIO_HOST_CAPACITY_PLAN="{\\"id\\":\\"g\\",\\"memoryMegabytes\\":$m}"\nexec "$@"\n`,{mode:0o755});
  const script=join(home,"check.ts");writeFileSync(script,`import {enterTypeCheckV1} from ${JSON.stringify(join(import.meta.dirname,"type-check-stage-guard.ts"))};\nawait enterTypeCheckV1(${JSON.stringify(script)},process.argv.slice(2),${JSON.stringify(home)});\nprocess.exit(1);\n`);
  const run=async(stops:string)=>{writeFileSync(log,"");const child=spawn(process.execPath,[script,"set"],{env:{PATH:`${bin}:${process.env.PATH}`,HOME:home,TMPDIR:process.env.TMPDIR??"/tmp",STOPS:stops},stdio:"ignore"}),code=await new Promise<number|null>(done=>child.once("exit",done));return [code,readFileSync(log,"utf8").trim().split("\n")];};
  assert.deepEqual(await run("1"),[1,["3584","7168"]]);assert.deepEqual(await run("0"),[1,["3584"]]);
 }finally{rmSync(home,{recursive:true,force:true});}
});
