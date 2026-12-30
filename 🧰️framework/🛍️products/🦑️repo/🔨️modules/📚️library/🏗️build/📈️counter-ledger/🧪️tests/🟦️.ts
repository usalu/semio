/** 📈️ Contract: a counter that survives a restart is the ledger plus the run, never falls, and is written atomically with no orphan temporary file; per-event counter files count one byte per event. Cross-checked with an independent Python sum and Ajv.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import Ajv from"ajv";
import{appendFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{testPythonV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{COUNTER_LEDGER_POLICY_V1,countEventV1,foldEventCountsV1,openCounterLedgerV1,parseCounterLedgerV1,readEventCountsV1,retireCounterTemporariesV1,type CounterGroupsV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};

const P=COUNTER_LEDGER_POLICY_V1,scratch:string[]=[],directory=():string=>{const path=mkdtempSync(join(tmpdir(),"ledger-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const ajv=new Ajv({strict:true,allErrors:true}),definition=(name:string)=>ajv.compile({definitions:schema.definitions,$ref:`#/definitions/${name}`});
const oracle=()=>{
 const python=testPythonV1(),run=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️oracle","🐍️.py")],{stdin:Buffer.from(JSON.stringify({...fixture,pattern:COUNTER_LEDGER_POLICY_V1.temporaryPattern}))});
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 return JSON.parse(run.stdout.toString()) as {cases:{total:CounterGroupsV1;restarts:number}[];temporaries:([string,number]|null)[]};
};

test("every fixture case is valid against its schema definition",()=>{
 const valid=definition("Case");
 for(const row of fixture.cases)expect(valid(row),JSON.stringify(valid.errors)).toBe(true);
});

test("the cumulative count over restarts equals the independent sum, and every written file is valid against the schema",()=>{
 const expected=oracle(),valid=definition("Ledger");
 fixture.cases.forEach((row,index)=>{
  const path=join(directory(),"nested","counters.json");
  for(const run of row.runs){
   const ledger=openCounterLedgerV1({path,name:"test-ledger",flushMilliseconds:3600000});
   ledger.bind(()=>run.groups as CounterGroupsV1);ledger.close();
  }
  const written=JSON.parse(readFileSync(path,"utf8")) as {groups:CounterGroupsV1;restarts:number};
  expect(valid(written),JSON.stringify(valid.errors)).toBe(true);
  expect(written.groups,row.name).toEqual(expected.cases[index]!.total);
  expect(written.restarts).toBe(expected.cases[index]!.restarts);
  expect<unknown>(written.groups,row.name).toEqual(row.total);
  expect<unknown>(parseCounterLedgerV1(readFileSync(path,"utf8"))?.groups).toEqual(row.total);
 });
});

test("a restarting process reads its persisted counters, the cumulative count includes the run in progress and never falls",()=>{
 const path=join(directory(),"counters.json");
 const first=openCounterLedgerV1({path,name:"cache",flushMilliseconds:3600000});let hits=5;first.bind(()=>({ac:{hits}}));first.close();
 const second=openCounterLedgerV1({path,name:"cache",flushMilliseconds:3600000});
 expect(second.total()).toEqual({ac:{hits:5}});expect(second.restarts).toBe(2);
 let run=0;second.bind(()=>({ac:{hits:run}}));
 for(const next of[0,1,4,4,9]){run=next;expect(second.total().ac!.hits).toBe(5+next);}
 second.flush();expect(JSON.parse(readFileSync(path,"utf8")).groups.ac.hits).toBe(14);second.close();
 expect(second.sinceMs).toBe(first.sinceMs);
});

test("a missing, torn or foreign file is an empty ledger, not a failure",()=>{
 for(const text of[undefined,"{\"version\":1,","[]","{\"version\":2}",JSON.stringify({version:1,name:"x",sinceMs:0,updatedMs:0,restarts:1,groups:{a:{b:-1}}}),JSON.stringify({version:1,name:"x",sinceMs:0,updatedMs:0,restarts:1,groups:{},extra:1})]){
  const path=join(directory(),"counters.json");if(text!==undefined)writeFileSync(path,text);
  const ledger=openCounterLedgerV1({path,name:"x",flushMilliseconds:3600000});
  expect(ledger.total()).toEqual({});expect(ledger.restarts).toBe(1);ledger.close();
 }
});

test("a flush writes only when a count changed, and a failed rename leaves no temporary file",()=>{
 const root=directory(),path=join(root,"counters.json");let now=1000;
 const ledger=openCounterLedgerV1({path,name:"cache",now:()=>now,flushMilliseconds:3600000});let hits=1;ledger.bind(()=>({ac:{hits}}));
 ledger.flush();const first=readFileSync(path,"utf8");now=2000;ledger.flush();expect(readFileSync(path,"utf8")).toBe(first);
 hits=2;now=3000;ledger.flush();expect(JSON.parse(readFileSync(path,"utf8")).updatedMs).toBe(3000);ledger.close();
 const blocked=join(root,"blocked");mkdirSync(join(blocked,"counters.json"),{recursive:true});writeFileSync(join(blocked,"counters.json","keep"),"x");
 const broken=openCounterLedgerV1({path:join(blocked,"counters.json"),name:"cache",flushMilliseconds:3600000});broken.bind(()=>({ac:{hits:1}}));broken.close();
 expect(readdirSync(blocked)).toEqual(["counters.json"]);
});

test("temporary files of a process that is gone or too old are retired, the caller's own and other files never, and the pattern equals Python's",()=>{
 const expected=oracle(),root=directory(),path=join(root,"counters.json"),now=Date.now();
 fixture.temporaries.forEach((name,index)=>{
  const found=new RegExp(COUNTER_LEDGER_POLICY_V1.temporaryPattern,"u").exec(name);
  expect(found===null?null:[found[1],Number(found[2])]).toEqual(expected.temporaries[index]);
 });
 for(const name of["counters.json.101.tmp","counters.json.102.tmp",`counters.json.${process.pid}.tmp`,"other.json.101.tmp","counters.json"])writeFileSync(join(root,name),"x");
 const removed=retireCounterTemporariesV1(path,now,pid=>pid===102);
 expect(removed).toEqual(["counters.json.101.tmp"]);
 expect(existsSync(join(root,"counters.json.102.tmp"))).toBe(true);
 expect(existsSync(join(root,`counters.json.${process.pid}.tmp`))).toBe(true);expect(existsSync(join(root,"other.json.101.tmp"))).toBe(true);
 expect(retireCounterTemporariesV1(path,now+COUNTER_LEDGER_POLICY_V1.temporaryMaximumAgeMilliseconds+60000,()=>true)).toEqual(["counters.json.102.tmp"]);
 expect(existsSync(join(root,"counters.json"))).toBe(true);
});

test("opening a ledger retires the temporary file of a dead writer",()=>{
 const root=directory(),path=join(root,"counters.json");let dead=2147483000;while(true){try{process.kill(dead,0);dead--;}catch{break;}}
 writeFileSync(join(root,`counters.json.${dead}.tmp`),"");
 openCounterLedgerV1({path,name:"cache",flushMilliseconds:3600000}).close();
 expect(readdirSync(root)).toEqual(["counters.json"]);
});

test("event counters append one byte per event, count across names and ignore a name that is none",()=>{
 const root=join(directory(),"events");
 for(let index=0;index<3;index++)countEventV1(root,"localHit",()=>1234);
 countEventV1(root,"nxHit");countEventV1(root,"../escape");countEventV1(undefined,"localHit");
 const read=readEventCountsV1(root,["localHit","nxHit","absent"]);
 expect(read.counts).toEqual({localHit:3,nxHit:1,absent:0});expect(read.sinceMs).toBe(1234);
 expect(statSync(join(root,"localHit")).size).toBe(3);expect(existsSync(join(root,"..","escape"))).toBe(false);
 expect(readEventCountsV1(join(root,"none"),["localHit"])).toEqual({counts:{localHit:0}});
});

const model=`import json,os,re,sys
d,e=sys.argv[1:];f=os.path.join(d,"folded",e);names=os.listdir(f) if os.path.isdir(f) else []
g=max([int(m[1]) for m in (re.fullmatch(r"base-(\\d+)\\.json",n) for n in names) if m],default=0)
b=json.load(open(os.path.join(f,"base-%d.json"%g))) if g else {"count":0,"merged":{}}
p=os.path.join(d,e);print((os.path.getsize(p) if os.path.exists(p) else 0)+b["count"]+sum(os.path.getsize(os.path.join(f,n))-b["merged"].get(n,0) for n in names if n.startswith("part-")))`;
const counted=(root:string,event:string):number=>{
 const ours=readEventCountsV1(root,[event]).counts[event]!,run=Bun.spawnSync([testPythonV1()!,"-I","-c",model,root,event]);
 expect(run.stderr.toString()).toBe("");expect(Number(run.stdout.toString()),"an independent count of the same files").toBe(ours);
 return ours;
};

test("a grown event file becomes a number: the count is the same after every step, an append that still reaches the part is counted, small files stay, and what is left is one small file",()=>{
 const root=join(directory(),"events"),folder=join(root,P.foldDirectory,"localHit"),step=P.foldSettledMilliseconds;let at=1_000_000;const fold=()=>foldEventCountsV1(root,["localHit","nxHit","../escape"],()=>at);
 mkdirSync(root,{recursive:true});writeFileSync(join(root,"localHit"),"1".repeat(P.foldMinimumBytes+7));writeFileSync(join(root,"nxHit"),"1".repeat(P.foldMinimumBytes-1));
 let want=P.foldMinimumBytes+7;expect(counted(root,"localHit")).toBe(want);
 fold();expect(existsSync(join(root,"localHit")),"renamed").toBe(false);expect(counted(root,"localHit")).toBe(want);
 countEventV1(root,"localHit");want++;const part=join(folder,readdirSync(folder)[0]!);appendFileSync(part,"1");want++;
 at+=step-1;fold();expect(readdirSync(folder)).toHaveLength(1);expect(counted(root,"localHit")).toBe(want);
 at++;fold();expect(readdirSync(folder).sort()[0]).toBe("base-1.json");expect(existsSync(part)).toBe(true);expect(counted(root,"localHit")).toBe(want);
 expect(definition("Base")(JSON.parse(readFileSync(join(folder,"base-1.json"),"utf8")))).toBe(true);
 appendFileSync(part,"11");want+=2;expect(counted(root,"localHit"),"a late append beside the base").toBe(want);
 fold();expect(existsSync(part)).toBe(true);expect(counted(root,"localHit")).toBe(want);
 fold();expect(readdirSync(folder)).toEqual(["base-2.json"]);expect(counted(root,"localHit")).toBe(want);
 expect(statSync(join(root,"localHit")).size+statSync(join(folder,"base-2.json")).size,"what is left on the disk").toBeLessThan(200);
 expect(statSync(join(root,"nxHit")).size,"a small file is not touched").toBe(P.foldMinimumBytes-1);expect(existsSync(join(root,P.foldDirectory,"nxHit"))).toBe(false);
 writeFileSync(join(root,"localHit"),"1".repeat(P.foldMinimumBytes));want+=P.foldMinimumBytes-1;
 for(const _ of [0,1,2]){fold();at+=step;expect(counted(root,"localHit")).toBe(want);}
 expect(readdirSync(folder)).toEqual(["base-3.json"]);
});

test("four processes count while two others fold as fast as they can: no event is lost, none counts twice, and the count never falls",async()=>{
 const root=join(directory(),"events"),module=JSON.stringify(join(import.meta.dir,"..","🟦️.ts")),each=4000;
 const run=(code:string)=>Bun.spawn([process.execPath,"-e",`const {countEventV1,foldEventCountsV1}=await import(${module});${code}`],{stdout:"pipe",stderr:"pipe"});
 const counters=Array.from({length:4},()=>run(`for(let index=0;index<${each};index++){countEventV1(${JSON.stringify(root)},"localHit");if(index%50===0)await Bun.sleep(1);}`));
 const folders=Array.from({length:2},()=>run(`for(;;){foldEventCountsV1(${JSON.stringify(root)},["localHit"],Date.now,{foldMinimumBytes:200,foldSettledMilliseconds:250});await Bun.sleep(3);}`));
 let last=0,falls=0,open=true;const all=Promise.all(counters.map(child=>child.exited)).then(codes=>{open=false;return codes;});
 while(open){const now=readEventCountsV1(root,["localHit"]).counts.localHit!;if(now<last)falls++;last=now;await Bun.sleep(2);}
 expect(await all).toEqual([0,0,0,0]);await Bun.sleep(600);for(const child of folders)child.kill();await Promise.all(folders.map(child=>child.exited));
 expect(falls).toBe(0);expect(counted(root,"localHit")).toBe(4*each);
 expect(Number(readdirSync(join(root,P.foldDirectory,"localHit")).filter(name=>name.startsWith("base-")).sort().at(-1)!.slice(5,-5)),"it was folded meanwhile").toBeGreaterThan(1);
},60000);

/** 🧾️ Contract: the periodic write of the ledger runs on the asynchronous file calls, so a serving process is never held by a contended volume (measured: 300 to 600 ms of `renameSync` every 5 s at load 60 on the coordinator), and the file still follows a changed count without anybody calling `flush`.
 * @see ../🟦️.ts */
test("the timer writes a changed count on its own and leaves no temporary file behind",async()=>{
 const root=directory(),path=join(root,"counters.json");let hits=1;
 const ledger=openCounterLedgerV1({path,name:"cache",flushMilliseconds:20});ledger.bind(()=>({ac:{hits}}));
 hits=7;
 for(let waited=0;waited<2000&&JSON.parse(readFileSync(path,"utf8")).groups.ac?.hits!==7;waited+=25)await new Promise(done=>setTimeout(done,25));
 expect(JSON.parse(readFileSync(path,"utf8")).groups.ac.hits).toBe(7);
 ledger.close();
 expect(readdirSync(root)).toEqual(["counters.json"]);
});
