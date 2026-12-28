/** 🚦️ Law of the guard of `type-check-stage.ts`, on an invented folder: quiet, then one at a time, then memory; a lock of a gone process is free; an interrupt frees it. Run: node --test type-check-stage-guard.test.ts */
import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {test} from "node:test";
import {bookedMegabytesV1,grantedMegabytesV1,holdTypeCheckV1,insideHubSlotV1,listedRankV1,processStartV1,TYPE_CHECK_LOCK_V1,TYPE_CHECK_WAITING_V1} from "./type-check-stage-guard.ts";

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

test("more than 100 files in all book more memory; an unreadable stage counts as small",()=>{
 const at=folder(),stage=(name:string,files:number)=>{mkdirSync(join(at,name));writeFileSync(join(at,name,"stage.json"),JSON.stringify({bases:Object.fromEntries(Array.from({length:files},(_,index)=>["f"+index,null]))}));return join(at,name);};
 try{
  const small=stage("small",60),half=stage("half",50),large=stage("large",101);
  assert.deepEqual([[small],[small,half],[large],[join(at,"none")],[]].map(bookedMegabytesV1),[5120,7168,7168,5120,5120]);
 }finally{rmSync(at,{recursive:true,force:true});}
});
