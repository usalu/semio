import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawn,spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import policy from"../🔣️.json"with{type:"json"};
import{WatchCancelledErrorV1,fleetFindingsOfWatchV1,renderWatchV1,scanWatchV1,validateWatchDocumentV1,watchDurationV1,watchLanguagesV1,watchPolicyV1,type WatchOperationV1}from"../🟦️.ts";
import{beginWatchedOperationV1,pruneWatchV1,readWatchRecordsV1,runWatchedStepV1,runWatchedStepsV1,scanWatchDirectoryV1,watchAliveV1,watchDirectoryV1}from"../🗄️store/🟦️.ts";
import{readFleetWatchV1}from"../🚢️fleet/🟦️.ts";

const ajv=new Ajv({strict:false,allowUnionTypes:true}),validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});
const PYTHON=process.platform==="win32"?"python":"python3",ORACLE=join(import.meta.dir,"🐍️oracle.py");
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-watch-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const record=(overrides:Partial<WatchOperationV1>={}):WatchOperationV1=>({version:1,id:"run-1",kind:"run",agent:"H1",pid:4242,startedAtMilliseconds:0,declared:[{id:"execute",budgetMilliseconds:60000}],stage:{id:"execute",enteredAtMilliseconds:0,budgetMilliseconds:60000,declared:true},beatAtMilliseconds:0,progress:null,history:[],endedAtMilliseconds:null,outcome:null,...overrides});
const oracle=(cases:unknown[]):Array<Array<{operation:string;state:string;inStageMilliseconds:number;overMilliseconds:number;quietMilliseconds:number;message:{en:string;de:string}}>>=>{
 const run=spawnSync(PYTHON,["-I",ORACLE],{input:JSON.stringify({policy:{quiet:policy.scan.quietMilliseconds,orphan:policy.scan.orphanGraceMilliseconds,texts:policy.texts},cases}),encoding:"utf8"});
 if(run.status!==0)throw Error("oracle failed: "+run.stderr);
 return JSON.parse(run.stdout);
};

test("policy, records and findings satisfy the closed schema under the repository validator and Ajv, and both reject the same mutations",()=>{
 const check=validator("Policy");
 expect(check(policy),JSON.stringify(check.errors?.[0])).toBe(true);
 expect(validateWatchDocumentV1("Policy",policy)).toEqual([]);
 const finding=scanWatchV1([record()],120000,{alive:()=>true})[0]!;
 const samples:Array<[string,unknown]>=[["Operation",record()],["Operation",record({stage:null,endedAtMilliseconds:5,outcome:"ok"})],["Finding",finding],["FleetFinding",fleetFindingsOfWatchV1([finding],"en")[0]]];
 for(const[name,value]of samples){expect(validator(name)(value),name).toBe(true);expect(validateWatchDocumentV1(name as never,value),name).toEqual([]);}
 const mutations:Array<[string,string,(value:any)=>void]>=[
  ["Operation","extra",value=>{value.extra=1;}],["Operation","pid0",value=>{value.pid=0;}],["Operation","badOutcome",value=>{value.outcome="done";}],["Operation","budget0",value=>{value.stage.budgetMilliseconds=0;}],["Operation","noKind",value=>{delete value.kind;}],["Operation","badId",value=>{value.id="a b";}],
  ["Finding","badState",value=>{value.state="late";}],["Finding","noMessageDe",value=>{delete value.message.de;}],
  ["Policy","oneLanguage",value=>{value.languages=["en"];}],["Policy","noKinds",value=>{value.kinds={};}],["Policy","extra",value=>{value.extra=1;}],["Policy","stageBudget0",value=>{value.kinds.run[0].budgetMilliseconds=0;}],["Policy","textMissingDe",value=>{delete value.texts.stuck.de;}],
 ];
 for(const[name,label,mutate]of mutations){
  const base=name==="Policy"?policy:name==="Finding"?finding:record(),copy=JSON.parse(JSON.stringify(base));mutate(copy);
  expect(validator(name)(copy),label).toBe(false);expect(validateWatchDocumentV1(name as never,copy).length,label).toBeGreaterThan(0);
 }
});

test("every text exists in English and German with the same placeholders, and every declared stage of every kind has a positive budget",()=>{
 const holes=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(row=>row[1]).sort();
 for(const[key,row]of Object.entries(policy.texts))expect(holes(row.en),key).toEqual(holes(row.de));
 for(const[kind,stages]of Object.entries(policy.kinds)){expect(new Set(stages.map(row=>row.id)).size,kind).toBe(stages.length);for(const row of stages)expect(row.budgetMilliseconds,`${kind}/${row.id}`).toBeGreaterThan(0);}
 expect(watchLanguagesV1({SEMIO_LANGUAGE:"de"})).toEqual(["de"]);
 expect(watchLanguagesV1({})).toEqual(["en","de"]);
});

test("durations render in both languages with the units of the policy",()=>{
 expect(watchDurationV1("en",0)).toBe("0 s");expect(watchDurationV1("en",59999)).toBe("59 s");expect(watchDurationV1("en",61000)).toBe("1 min 01 s");
 expect(watchDurationV1("en",3723000)).toBe("1 h 02 min 03 s");expect(watchDurationV1("de",3723000)).toBe("1 Std. 02 Min. 03 s");expect(watchDurationV1("de",-5)).toBe("0 s");
});

const corpus=():{now:number;alive:number[];records:WatchOperationV1[]}[]=>{
 const base=1_000_000,cases:{now:number;alive:number[];records:WatchOperationV1[]}[]=[];
 const at=(entered:number,beat:number,extra:Partial<WatchOperationV1>={},budget=60000,declared=true)=>record({stage:{id:"execute",enteredAtMilliseconds:base+entered,budgetMilliseconds:budget,declared},beatAtMilliseconds:base+beat,...extra});
 cases.push({now:base+120000,alive:[4242],records:[at(0,0)]});
 cases.push({now:base+120000,alive:[4242],records:[at(0,110000)]});
 cases.push({now:base+60000,alive:[4242],records:[at(0,0)]});
 cases.push({now:base+60001,alive:[4242],records:[at(0,0)]});
 cases.push({now:base+120000,alive:[4242],records:[at(0,90000),at(0,89999,{id:"run-2"})]});
 cases.push({now:base+120000,alive:[],records:[at(0,0)]});
 cases.push({now:base+14999,alive:[],records:[at(10000,0)]});
 cases.push({now:base+15000,alive:[],records:[at(10000,0)]});
 cases.push({now:base+120000,alive:[4242],records:[at(0,0,{id:"run-3"},60000,false)]});
 cases.push({now:base+120000,alive:[4242],records:[at(0,0,{endedAtMilliseconds:base+1,outcome:"ok",stage:null})]});
 cases.push({now:base+120000,alive:[4242],records:[record({stage:null})]});
 cases.push({now:base+5000000,alive:[1,2,3],records:[at(0,4999000,{id:"a",pid:1}),at(0,0,{id:"b",pid:2}),at(0,0,{id:"c",pid:9}),at(1000,2000,{id:"d",pid:3},1000)]});
 let seed=12345;const next=(limit:number)=>{seed=(seed*1103515245+12345)&0x7fffffff;return seed%limit;};
 for(let index=0;index<300;index++){
  const now=base+next(8_000_000),records:WatchOperationV1[]=[],count=1+next(5),alive:number[]=[];
  for(let row=0;row<count;row++){
   const entered=next(7_000_000),beat=entered+next(Math.max(1,now-base-entered+1)),budget=1+next(3_000_000),pid=100+row;
   if(next(2)===0)alive.push(pid);
   records.push(at(entered,beat,{id:`op-${index}-${row}`,agent:next(2)?"H7":"agent.x",pid,kind:next(2)?"land":"graph-read",...next(9)===0?{endedAtMilliseconds:base+beat,outcome:"failed",stage:null}:{}},budget,next(4)!==0));
  }
  cases.push({now,alive,records});
 }
 return cases;
};

test("the scan equals the independent Python model on handwritten boundary cases and 300 random cases, messages included",()=>{
 const cases=corpus(),expected=oracle(cases);
 expect(expected.length).toBe(cases.length);
 let named=0;
 cases.forEach((one,index)=>{
  const mine=scanWatchV1(one.records,one.now,{alive:pid=>one.alive.includes(pid)}).map(row=>({operation:row.operation,state:row.state,inStageMilliseconds:row.inStageMilliseconds,overMilliseconds:row.overMilliseconds,quietMilliseconds:row.quietMilliseconds,message:row.message}));
  expect(mine,`case ${index}`).toEqual(expected[index]! as never);named+=mine.length;
 });
 expect(named).toBeGreaterThan(100);
 const states=new Set(cases.flatMap(one=>scanWatchV1(one.records,one.now,{alive:pid=>one.alive.includes(pid)}).map(row=>row.state)));
 expect([...states].sort()).toEqual(["orphaned","slow","stuck"]);
});

test("boundaries: exactly on the budget is fine, one millisecond over is slow while alive and beating, stuck once silent, orphaned when the process is gone",()=>{
 const base=1_000_000,make=(beat:number)=>record({stage:{id:"execute",enteredAtMilliseconds:base,budgetMilliseconds:60000,declared:true},beatAtMilliseconds:base+beat});
 const scan=(now:number,beat:number,alive=true)=>scanWatchV1([make(beat)],base+now,{alive:()=>alive}).map(row=>row.state);
 expect(scan(60000,0)).toEqual([]);expect(scan(60001,59000)).toEqual(["slow"]);expect(scan(90000,59999)).toEqual(["stuck"]);expect(scan(90000,60001)).toEqual(["slow"]);expect(scan(90000,60000)).toEqual(["stuck"]);
 expect(scan(14999,0,false)).toEqual([]);expect(scan(15000,0,false)).toEqual(["orphaned"]);expect(scan(15000,14999,false)).toEqual([]);
});

test("the status text names each finding in both languages, or says that nothing is stuck; fleet findings carry the severity of the policy",()=>{
 const found=scanWatchV1([record({id:"show-projects-1",agent:"H12",kind:"graph-read",stage:{id:"load",enteredAtMilliseconds:0,budgetMilliseconds:300000,declared:true},beatAtMilliseconds:0})],2_220_000,{alive:()=>true});
 expect(found.length).toBe(1);
 expect(found[0]!.message.en).toBe("show-projects-1 (graph-read, agent H12) is stuck at stage load: 37 min 00 s in the stage, budget 5 min 00 s, no sign of life for 37 min 00 s.");
 expect(found[0]!.message.de).toBe("show-projects-1 (graph-read, Agent H12) steckt fest in Stufe load: 37 Min. 00 s in der Stufe, Budget 5 Min. 00 s, seit 37 Min. 00 s kein Lebenszeichen.");
 expect(renderWatchV1(["en","de"],found)).toEqual(["EN: "+found[0]!.message.en,"DE: "+found[0]!.message.de]);
 expect(renderWatchV1(["de"],[])).toEqual(["keine Operation steckt fest"]);
 expect(renderWatchV1(["en","de"],[])).toEqual(["EN: no operation is stuck","DE: keine Operation steckt fest"]);
 const fleet=fleetFindingsOfWatchV1(found,"de")[0]!;
 expect(fleet.id).toBe("operation-stuck");expect(fleet.severity).toBe("alert");expect(fleet.subject).toBe("H12 show-projects-1");expect(fleet.text).toBe(found[0]!.message.de);
 const slow=scanWatchV1([record({beatAtMilliseconds:119000})],120000,{alive:()=>true});
 expect(fleetFindingsOfWatchV1(slow,"en")[0]!.severity).toBe("warn");
});

test("the registry writes whole records on every stage change, throttles beats, keeps the history and ends the operation",scratch(async directory=>{
 let clock=1_000;const now=()=>clock,handle=beginWatchedOperationV1({directory,kind:"land",agent:"H9 x",now,pid:process.pid});
 const file=()=>JSON.parse(readFileSync(join(directory,`${handle.id}.json`),"utf8")) as WatchOperationV1;
 expect(file().stage).toBeNull();expect(file().agent).toBe("H9_x");expect(file().declared.map(row=>row.id)).toEqual(watchPolicyV1.kinds.land.map(row=>row.id));
 clock=2_000;handle.stage("gates");expect(file().stage).toEqual({id:"gates",enteredAtMilliseconds:2000,budgetMilliseconds:1_800_000,declared:true});
 clock=2_100;handle.beat({done:1,total:7});expect(file().beatAtMilliseconds).toBe(2000);expect(handle.record().beatAtMilliseconds).toBe(2100);
 clock=3_100;handle.beat({done:2,total:7});expect(file().beatAtMilliseconds).toBe(3100);expect(file().progress).toEqual({done:2,total:7});
 clock=4_000;handle.stage("unlisted");expect(file().stage).toEqual({id:"unlisted",enteredAtMilliseconds:4000,budgetMilliseconds:watchPolicyV1.fallbackBudgetMilliseconds,declared:false});expect(file().history).toEqual([{id:"gates",enteredAtMilliseconds:2000,leftAtMilliseconds:4000}]);
 clock=5_000;handle.end("ok");expect(file().outcome).toBe("ok");expect(file().stage).toBeNull();expect(file().history.length).toBe(2);expect(validateWatchDocumentV1("Operation",file())).toEqual([]);
 handle.end("failed");expect(file().outcome).toBe("ok");
 expect(readdirSync(directory).filter(name=>name.endsWith(".tmp"))).toEqual([]);
}));

test("another process reads only whole records while a writer replaces them thousands of times, and a dead writer is named orphaned",scratch(async directory=>{
 const script=join(directory,"writer.ts"),module=join(import.meta.dir,"..","🗄️store","🟦️.ts");
 writeFileSync(script,`import{beginWatchedOperationV1}from${JSON.stringify(module)};const h=beginWatchedOperationV1({directory:process.argv[2],kind:"run",agent:"writer"+process.argv[3]});h.stage("execute");for(let i=0;i<${process.platform==="win32"?200:1500};i++){h.stage(i%2?"execute":"plan");h.beat({done:i,total:null});}if(process.argv[4]!=="die")h.end("ok");process.exit(0);`);
 const writers=[0,1,2].map(index=>new Promise<number>(resolve=>{const child=spawn(process.execPath,[script,directory,String(index),index===2?"die":"live"],{stdio:"ignore"});child.on("exit",code=>resolve(code??1));}));
 let reads=0,invalid=0,live=true;
 const reader=(async()=>{while(live){const row=readWatchRecordsV1(directory);reads++;invalid+=row.invalid;await new Promise(resolve=>setTimeout(resolve,1));}})();
 expect((await Promise.all(writers)).every(code=>code===0)).toBe(true);live=false;await reader;
 expect(reads).toBeGreaterThan(5);expect(invalid).toBe(0);
 const all=readWatchRecordsV1(directory);expect(all.records.length).toBe(3);
 const scan=scanWatchDirectoryV1(directory,{now:Date.now()+watchPolicyV1.scan.orphanGraceMilliseconds+1000,prune:false});
 expect(scan.findings.map(row=>`${row.agent}:${row.state}`)).toEqual(["writer2:orphaned"]);
 expect(watchAliveV1(process.pid)).toBe(true);
}));

test("prune removes only old ended records and old temporary files; unreadable files are counted, not thrown",scratch(async directory=>{
 const handle=beginWatchedOperationV1({directory,kind:"run",agent:"a",now:()=>1000});handle.stage("plan");handle.end("ok");
 const open=beginWatchedOperationV1({directory,kind:"run",agent:"b",now:()=>1000});open.stage("plan");
 writeFileSync(join(directory,"broken.json"),"{");writeFileSync(join(directory,"old.json.abcd.tmp"),"x");utimesSync(join(directory,"old.json.abcd.tmp"),1,1);
 expect(readWatchRecordsV1(directory).invalid).toBe(1);
 expect(pruneWatchV1(directory,1000+watchPolicyV1.store.endedKeepMilliseconds-1)).toBe(0);
 expect(pruneWatchV1(directory,1000+watchPolicyV1.store.endedKeepMilliseconds+1)).toBe(2);
 expect(readdirSync(directory).sort()).toEqual(["broken.json",`${open.id}.json`].sort());
}));

test("the fleet reader answers from the registry alone, bilingual on request, and reports its source row; a missing directory is an empty answer",scratch(async directory=>{
 const environment={SEMIO_WATCHDOG_DIR:join(directory,"ops")};
 expect(watchDirectoryV1(directory,environment)).toBe(join(directory,"ops"));
 const empty=await readFleetWatchV1({root:directory,environment,language:"en",now:()=>1});expect(empty.source.ok).toBe(true);expect(empty.findings).toEqual([]);
 const handle=beginWatchedOperationV1({directory:join(directory,"ops"),kind:"graph-read",agent:"H3",now:()=>1000,pid:process.pid});handle.stage("load");
 const late=await readFleetWatchV1({root:directory,environment,language:"de",now:()=>1000+3_600_000});
 expect(late.operations).toBe(1);expect(late.findings.length).toBe(1);expect(late.findings[0]!.id).toBe("operation-stuck");expect(late.findings[0]!.text).toContain("steckt fest in Stufe load");
 expect(validator("FleetFinding")(late.findings[0])).toBe(true);
}));

test("a cancelled operation never enters a stage and never runs the work; a cancellation during the work ends it as cancelled",scratch(async directory=>{
 let worked=0;const controller=new AbortController(),handle=beginWatchedOperationV1({directory,kind:"run",agent:"c",signal:controller.signal});
 expect(await runWatchedStepV1(handle,"plan",()=>{worked++;return 7;})).toBe(7);
 controller.abort();
 await expect(runWatchedStepV1(handle,"execute",()=>{worked++;})).rejects.toBeInstanceOf(WatchCancelledErrorV1);
 expect(worked).toBe(1);const saved=JSON.parse(readFileSync(join(directory,`${handle.id}.json`),"utf8")) as WatchOperationV1;expect(saved.outcome).toBe("cancelled");expect(saved.history.map(row=>row.id)).toEqual(["plan"]);
 const second=beginWatchedOperationV1({directory,kind:"run",agent:"c"});
 await expect(runWatchedStepV1(second,"execute",async signal=>{second.cancel("operator");await new Promise((_resolve,reject)=>signal.aborted?reject(new Error("aborted")):signal.addEventListener("abort",()=>reject(new Error("aborted"))));})).rejects.toThrow("aborted");
 expect((JSON.parse(readFileSync(join(directory,`${second.id}.json`),"utf8")) as WatchOperationV1).outcome).toBe("cancelled");
 expect(existsSync(directory)).toBe(true);void runWatchedStepsV1;void mkdirSync;
}));
