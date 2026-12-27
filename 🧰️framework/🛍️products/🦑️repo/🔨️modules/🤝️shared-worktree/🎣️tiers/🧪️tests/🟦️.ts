import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,renameSync,rmSync,statSync,symlinkSync,truncateSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {ReplicaBookV1} from "../../🔁️replica/🟦️.ts";
import {STALE_WRITER_POLICY_V1,blindPutVerdictV1,publishBaseVerdictV1,fileBeforeApplyV1,keptEditVerdictV1,replayVerdictV1,keptClashVerdictV1,keptBurstV1,keptReapplyV1,appliedRunContinuousV1,putBaseVerdictV1,KEPT_CLASH_POLICY_V1,contentFirstSeenV1,staleWriterVerdictV1,ANCESTRY_POLICY_V1,ancestorPutVerdictV1,gitBlobIdOfFileV1,gitBlobIdV1,baseGuardVerdictV1,lineageRelationV1,setGateVerdictV1,setVerdictV1,setPlanV1,SET_POLICY_V1,heldPutVerdictV1,heldFastForwardV1,retiredPutVerdictV1,newPathPutVerdictV1,probationPutVerdictV1,unprovenRevertIsStaleV1,contentOrderV1,unpublishedEditVerdictV1,UNPUBLISHED_EDIT_POLICY_V1,incomingFateV1,breachAuthorityVerdictV1,retirementWatchVerdictV1,LIFT_REASON_TEXTS_V1,RETIREMENT_POLICY_V1,fallbackCodeV1,ECHO_REVERT_POLICY_V1,echoRevertVerdictV1,STALE_BASE_POLICY_V1,staleBaseVerdictV1,RECENT_HASH_RING_POLICY_V1,heldReleaseVerdictV1,absentHeadVerdictV1,REJUDGE_POLICY_V1,rejudgeVerdictV1,ringPushV1,ringVerdictV1,jumpPublishVerdictV1,rebaselineVerdictV1,rebaselineEditVerdictV1,liftResyncVerdictV1,registerLagVerdictV1,driftAuditVerdictV1,driftAuditDueV1,driftAuditStarvedV1,heldBatchReleasedV1,staleHoldReleaseVerdictV1,DRIFT_AUDIT_POLICY_V1,publishGroundVerdictV1,staleContentVerdictV1,PUBLISH_FLOOR_POLICY_V1,publishGateVerdictV1,type PublishObservationV1,type EventDaemonGenerationV1,type ScanCursorV1,decodeScanCursorV1,EVENT_DAEMON_POLICY_V1,eventDaemonGenerationV1,eventDaemonStepV1,DirectoryTableV1,encodeScanCursorV1,eventSourceStartV1,eventSourceStepV1,recencyOrderV1,publishSplitV1,recentDirectoriesV1,scanCursorAtV1,scanResumeV1,ensureHintsV1,hintBytesLimitV1,hookBytesLimitV1,hookCommandV1,HotSetV1,hintsPathV1,LatencyV1,nextDelayV1,silentLatencyV1,TierClocksV1,normaliseHintPathV1,parseHintTextV1,parseHookInputV1,percentileV1,readHintsV1,writeHintV1} from "../🟦️.ts";

const readAndAcknowledge=async(root:string,limit?:number):Promise<string[]>=>{
 const receipts=await readHintsV1(root,limit);
 for(const receipt of receipts)await receipt.acknowledge();
 return [...new Set(receipts.flatMap(receipt=>receipt.paths))];
};

const ajv=new Ajv({strict:true,allowUnionTypes:true}),python=testPythonV1(),scratch:string[]=[],posixTest=process.platform==="win32"?test.skip:test;
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`tiers-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the fixture is valid against the schema",()=>{
 const check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors?.[0])).toBe(true);
});

test("the Python oracle reproduces every path, hint, hook and percentile vector with numpy and jsonschema",()=>{
 const result=Bun.spawnSync([python!,"-E",join(import.meta.dirname,"🐍️.py")],{stdout:"pipe",stderr:"pipe"});
 expect(result.exitCode,result.stdout.toString()+result.stderr.toString()).toBe(0);
 expect(result.stdout.toString()).toContain("0 mismatches");
});

for(const row of fixture.paths)test(`hint path vector: ${row.name}`,async()=>{
 const parent=temp("path"),root=join(parent,"worktree"),outside=join(parent,"outside");
 mkdirSync(root);mkdirSync(outside);
 expect(await normaliseHintPathV1(root,row.raw.replaceAll("{root}",root).replaceAll("{outside}",outside))).toBe(row.expect??undefined);
});

for(const row of fixture.hints)test(`hint text and receipt vector: ${row.name}`,async()=>{
 const root=temp("hint-vector"),directory=await ensureHintsV1(root),file=join(directory,"vector.hint");
 writeFileSync(file,row.text);
 expect(parseHintTextV1(row.text)).toEqual(row.expect);
 const receipts=await readHintsV1(root);
 expect(receipts.flatMap(receipt=>receipt.paths)).toEqual(row.expect);
 expect(existsSync(file)).toBe(row.expect.length>0);
 for(const receipt of receipts)await receipt.acknowledge();
 expect(existsSync(file)).toBe(false);
});
for(const row of fixture.hooks)test(`hook payload vector: ${row.name}`,()=>{expect(parseHookInputV1(row.text)).toEqual(row.expect);});

for(const row of fixture.percentiles)test(`percentile vector: ${row.name}`,()=>{
 expect(percentileV1(row.values,50)).toBe(row.p50);
 expect(percentileV1(row.values,95)).toBe(row.p95);
});

for(const row of fixture.delays)test(`tier delay vector: ${row.name}`,()=>{expect(nextDelayV1(row.floor,row.cost,row.duty)).toBe(row.expect);});

for(const row of fixture.latencies)test(`latency vector: ${row.name}`,()=>{
 let clock=1_000_000;
 const latency=new LatencyV1(100,600_000,3_600_000,()=>clock);
 for(const step of row.steps as {do:string;ms?:number;count?:number;report?:Record<string,unknown>}[]){
  if(step.do==="advance")clock+=step.ms!;
  else if(step.do==="expect")expect(latency.report()).toMatchObject(step.report!);
  else for(let index=0;index<(step.count??1);index++)(step.do==="publish"?latency.publish:latency.apply).call(latency,step.ms!+index);
 }
});

for(const row of fixture.hotSets)test(`hot set vector: ${row.name}`,()=>{
 const hot=new HotSetV1(row.limit,row.ttl);
 for(const step of row.steps as {do:string;at:number;path?:string;paths?:string[];count?:number;snapshot?:string[];has?:Record<string,boolean>}[]){
  if(step.do==="note")hot.note(step.path!,step.at);
  else if(step.do==="noteMany")hot.noteMany(step.paths!,step.count!,step.at);
  else{
   if(step.snapshot!==undefined)expect(hot.snapshot(step.at)).toEqual(step.snapshot);
   for(const [path,present] of Object.entries(step.has??{}))expect(hot.has(path),path).toBe(present);
  }
 }
});

for(const row of fixture.tierClocks)test(`tier clock vector: ${row.name}`,()=>{
 const clocks=new TierClocksV1();
 for(const record of row.records)clocks.record(record.tier as "hot",record.cost,nextDelayV1(record.floor,record.cost,record.duty));
 expect(clocks.report()).toMatchObject(row.expect);
});

test("the latency sampler keeps the newest 100 samples, rounds, clamps small skew and drops edits older than ten minutes",()=>{
 const latency=new LatencyV1();
 expect(latency.report()).toEqual({publishMs:{p50:null,p95:null},applyMs:{p50:null,p95:null},samples:{publish:0,apply:0},tiers:silentLatencyV1().tiers});
 for(let value=1;value<=150;value++)latency.publish(value);
 latency.apply(-30);latency.apply(12.6);latency.apply(700_000);latency.apply(-700_000);latency.apply(Number.NaN);latency.apply(Infinity);
 expect(latency.report()).toEqual({publishMs:{p50:100,p95:145},applyMs:{p50:0,p95:13},samples:{publish:100,apply:2},tiers:new LatencyV1().report().tiers});
});

test("the hot set keeps the newest paths up to its limit, renews a path that is noted again, expires after the ttl and ignores bulk notes",()=>{
 const hot=new HotSetV1(3,1000);
 hot.note("a",0);hot.note("b",10);hot.note("c",20);hot.note("a",30);hot.note("d",40);
 expect(hot.snapshot(40)).toEqual(["c","a","d"]);
 expect(hot.snapshot(1025)).toEqual(["a","d"]);
 expect(hot.snapshot(1100)).toEqual([]);
 hot.noteMany(["x","y"],501,1100);
 expect(hot.has("x")).toBe(false);
 hot.noteMany(["x","y"],2,1100);
 expect(hot.snapshot(1100)).toEqual(["x","y"]);
 expect(new HotSetV1().limit).toBe(20_000);expect(new HotSetV1().ttlMilliseconds).toBe(600_000);
});

test("the directory table visits every present directory once per pass, forgets deleted ones, and learns a deleted directory again",()=>{
 const book=new ReplicaBookV1(),table=new DirectoryTableV1(book),names=(): string[]=>{const found:string[]=[];table.begin();for(let id=table.next();id>=0;id=table.next())found.push(table.nameAt(id));return found;};
 for(let index=0;index<3000;index++)table.set(`d${index}`,index);
 table.set("",5);
 expect(table.size).toBe(3001);expect(table.get("d7")).toBe(7);expect(table.has("nope")).toBe(false);
 expect(names()).toHaveLength(3001);
 for(let index=0;index<3000;index+=2)table.delete(`d${index}`);
 table.delete("never-known");
 expect(table.size).toBe(1501);expect(table.get("d2")).toBeUndefined();
 const kept=names();
 expect(kept).toHaveLength(1501);expect(kept).toContain("");expect(kept).not.toContain("d4");
 table.set("d4",99);
 expect(table.get("d4")).toBe(99);
 const again=names();
 expect(again).toHaveLength(1502);expect(new Set(again).size).toBe(1502);
 table.set("d4",100);
 expect(table.get("d4")).toBe(100);expect(table.size).toBe(1502);
});

test("a hint file round-trips: the dot-named temp file is invisible, paths are normalised and deduplicated in file order, outside and sealed paths are dropped, and every file is consumed",async()=>{
 const parent=temp("hints"),root=join(parent,"worktree");
 mkdirSync(join(root,"a"),{recursive:true});
 const first=await writeHintV1(root,["a/one.txt",join(root,"a","two.txt"),"../outside.txt",".cache/f/state.json"]);
 await Bun.sleep(2);
 const second=await writeHintV1(root,["a/one.txt","three.txt"]);
 const directory=hintsPathV1(root);
 expect(first.endsWith(".hint")).toBe(true);expect(readdirSync(directory).sort()).toEqual([first,second].sort());
 expect(readFileSync(join(directory,first),"utf8")).toBe(["a/one.txt",join(root,"a","two.txt"),"../outside.txt",".cache/f/state.json"].join("\0"));
 writeFileSync(join(directory,".unfinished"),"half");
 expect(await readAndAcknowledge(root)).toEqual(["a/one.txt","a/two.txt","three.txt"]);
 expect(readdirSync(directory)).toEqual([".unfinished"]);
 expect(await readAndAcknowledge(root)).toEqual([]);
 const old=(Date.now()-120_000)/1000;
 utimesSync(join(directory,".unfinished"),old,old);
 await readAndAcknowledge(root);
 expect(readdirSync(directory)).toEqual([]);
});

test("a hint file above the size limit is removed unread, the take stops at the path limit, and a missing directory yields nothing",async()=>{
 const root=temp("limits");
 expect(await readAndAcknowledge(root)).toEqual([]);
 const directory=await ensureHintsV1(root);
 writeFileSync(join(directory,"big.hint"),"x".repeat(hintBytesLimitV1+1));
 for(const name of ["a.txt","b.txt","c.txt"]){await writeHintV1(root,[name]);await Bun.sleep(3);}
 expect(await readAndAcknowledge(root,2)).toEqual(["a.txt","b.txt"]);
 expect(readdirSync(directory).filter(name=>name.endsWith(".hint")).sort()).toHaveLength(2);
 expect(await readAndAcknowledge(root)).toEqual(["c.txt"]);
 expect(existsSync(join(directory,"big.hint"))).toBe(false);
});

test("hint receipts replay before acknowledgement and retain hints replaced or edited after observation",async()=>{
 const root=temp("receipts"),directory=await ensureHintsV1(root);
 const first=join(directory,"a.hint"),second=join(directory,"b.hint"),replacement=join(directory,".replacement");
 writeFileSync(first,"same.ts\0one.ts");writeFileSync(second,"same.ts\0two.ts");
 const [a,b]=await readHintsV1(root);
 expect([a,b].map(({name,paths})=>({name,paths}))).toEqual([{name:"a.hint",paths:["same.ts","one.ts"]},{name:"b.hint",paths:["same.ts","two.ts"]}]);
 expect((await readHintsV1(root)).map(receipt=>receipt.name)).toEqual([a.name,b.name]);
 writeFileSync(replacement,"same.ts\0new.ts");renameSync(replacement,first);
 writeFileSync(second,"same.ts\0six.ts");
 expect(await a.acknowledge()).toBe(true);expect(await b.acknowledge()).toBe(true);
 const current=await readHintsV1(root);
 expect(current.flatMap(receipt=>receipt.paths)).toEqual(["same.ts","new.ts","same.ts","six.ts"]);
 expect(await current[0].acknowledge()).toBe(true);expect(await current[0].acknowledge()).toBe(true);
 expect((await readHintsV1(root)).map(receipt=>receipt.name)).toEqual([b.name]);
});

test("a receipt never splits a finished file and duplicate files consume the read budget",async()=>{
 const root=temp("receipt-budget"),directory=await ensureHintsV1(root);
 writeFileSync(join(directory,"a.hint"),"one.ts\0two.ts\0three.ts");
 for(const name of ["b.hint","c.hint","d.hint"])writeFileSync(join(directory,name),"one.ts");
 const [first]=await readHintsV1(root,2);
 expect(first.paths).toEqual(["one.ts","two.ts","three.ts"]);
 expect((await readHintsV1(root,2,Date.now(),new Map([[first.name,1]]))).map(receipt=>receipt.name)).toEqual(["b.hint","c.hint"]);
 await first.acknowledge();
 const files=await readHintsV1(root,2);
 expect(files.map(receipt=>receipt.name)).toEqual(["b.hint","c.hint"]);
 for(const receipt of files)await receipt.acknowledge();
 expect((await readHintsV1(root,2)).map(receipt=>receipt.name)).toEqual(["d.hint"]);
 for(let index=0;index<65;index++)writeFileSync(join(directory,`repeat-${index}.hint`),"one.ts");
 const capped=await readHintsV1(root);
 expect(capped).toHaveLength(64);
 for(const receipt of capped)await receipt.acknowledge();
 expect((await readHintsV1(root)).flatMap(receipt=>receipt.paths)).toEqual(["one.ts","one.ts"]);
});

test("finished directory entries do not exhaust the budget before a regular hint",async()=>{
 const root=temp("hint-entry-type"),directory=await ensureHintsV1(root);
 for(let index=0;index<65;index++)mkdirSync(join(directory,`a-${index}.hint`));
 writeFileSync(join(directory,"z.hint"),"later.ts");
 expect((await readHintsV1(root)).flatMap(receipt=>receipt.paths)).toEqual(["later.ts"]);
 expect(readdirSync(directory)).toHaveLength(66);
});

posixTest("a hint cursor reaches later files across capped reads while inaccessible hints remain pending",async()=>{
 if(process.getuid?.()===0)return;
 const root=temp("hint-cursor"),directory=await ensureHintsV1(root),cursor:{after?:string}={};
 for(let index=0;index<65;index++){
  const file=join(directory,`a-${index.toString().padStart(2,"0")}.hint`);
  writeFileSync(file,"earlier.ts");chmodSync(file,0o000);
 }
 writeFileSync(join(directory,"y.hint"),"later.ts");
 writeFileSync(join(directory,"z.hint"),"one.ts\0two.ts\0three.ts");
 expect(await readHintsV1(root,undefined,undefined,undefined,cursor)).toEqual([]);
 expect(cursor.after).toBe("a-63.hint");
 const [later]=await readHintsV1(root,3,undefined,undefined,cursor);
 expect(later.paths).toEqual(["later.ts"]);
 expect(cursor.after).toBe("y.hint");
 expect(await later.acknowledge()).toBe(true);
 const [whole]=await readHintsV1(root,1,undefined,undefined,cursor);
 expect(whole.paths).toEqual(["one.ts","two.ts","three.ts"]);
 expect(await whole.acknowledge()).toBe(true);
 expect(readdirSync(directory)).toHaveLength(65);
 chmodSync(join(directory,"a-00.hint"),0o600);
 expect((await readHintsV1(root,1,undefined,undefined,cursor)).flatMap(receipt=>receipt.paths)).toEqual(["earlier.ts"]);
});

posixTest("a hint left outside the aggregate byte budget is read on the next pass",async()=>{
 if(process.getuid?.()===0)return;
 const root=temp("hint-byte-cursor"),directory=await ensureHintsV1(root),cursor:{after?:string}={};
 const blocked=join(directory,"a.hook");
 writeFileSync(blocked,"");truncateSync(blocked,hookBytesLimitV1);chmodSync(blocked,0o000);
 writeFileSync(join(directory,"z.hint"),"later.ts");
 expect(await readHintsV1(root,undefined,undefined,undefined,cursor)).toEqual([]);
 expect(cursor.after).toBe("a.hook");
 expect((await readHintsV1(root,undefined,undefined,undefined,cursor)).flatMap(receipt=>receipt.paths)).toEqual(["later.ts"]);
 expect(existsSync(blocked)).toBe(true);
});

posixTest("an acknowledgement denied by directory permissions can be retried",async()=>{
 if(process.getuid?.()===0)return;
 const root=temp("hint-permission"),directory=await ensureHintsV1(root),name=await writeHintV1(root,["one.ts"]);
 const [receipt]=await readHintsV1(root);
 chmodSync(directory,0o555);
 try{
  expect(await receipt.acknowledge()).toBe(false);
  expect(existsSync(join(directory,name))).toBe(true);
 }finally{chmodSync(directory,0o1777);}
 expect(await receipt.acknowledge()).toBe(true);
 expect(existsSync(join(directory,name))).toBe(false);
});

posixTest("the drop directory is open to every local account and an absolute path through a symbolic link of the worktree is found",async()=>{
 const parent=temp("alias"),real=join(parent,"real"),alias=join(parent,"alias");
 mkdirSync(join(real,"d"),{recursive:true});symlinkSync(real,alias);
 writeFileSync(join(real,"d","f.txt"),"x");
 const directory=await ensureHintsV1(alias);
 expect(statSync(directory).mode&0o7777).toBe(0o1777);
 expect(await normaliseHintPathV1(alias,join(real,"d","f.txt"))).toBe("d/f.txt");
 expect(await normaliseHintPathV1(real,join(alias,"d","f.txt"))).toBe("d/f.txt");
 expect(await normaliseHintPathV1(alias,join(parent,"elsewhere","f.txt"))).toBeUndefined();
});

test("a latency sample leaves the report one hour after it was taken, so an outlier of a blocked period does not describe a quiet machine",()=>{
 let clock=1_000_000;
 const latency=new LatencyV1(100,600_000,3_600_000,()=>clock);
 latency.publish(491_421);latency.apply(9000);
 expect(latency.report()).toMatchObject({publishMs:{p50:491_421,p95:491_421},applyMs:{p50:9000,p95:9000},samples:{publish:1,apply:1}});
 clock+=1_800_000;
 for(const milliseconds of [40,50,60])latency.publish(milliseconds);
 expect(latency.report().publishMs.p95).toBe(491_421);
 clock+=1_800_001;
 latency.publish(70);
 expect(latency.report()).toMatchObject({publishMs:{p50:50,p95:70},applyMs:{p50:null,p95:null},samples:{publish:4,apply:0}});
 clock+=3_600_001;
 expect(latency.report()).toMatchObject({publishMs:{p50:null,p95:null},samples:{publish:0,apply:0}});
});

test("a tier waits the larger of its interval and the time that keeps its duty cycle, and the clocks report cost and duty",()=>{
 expect(nextDelayV1(2000,100,10)).toBe(2000);
 expect(nextDelayV1(2000,1000,10)).toBe(9000);
 expect(nextDelayV1(90_000,42_000,5)).toBe(798_000);
 expect(nextDelayV1(300,60,8)).toBe(690);
 const clocks=new TierClocksV1();
 expect(clocks.report().sweep).toEqual({passes:0,lastMs:null,dutyPercent:null});
 clocks.record("sweep",400,nextDelayV1(2000,400,10));clocks.record("sweep",1000,nextDelayV1(2000,1000,10));
 expect(clocks.report().sweep).toEqual({passes:2,lastMs:1000,dutyPercent:10});
 clocks.record("walk",42_000,nextDelayV1(90_000,42_000,5));
 expect(clocks.report().walk).toEqual({passes:1,lastMs:42_000,dutyPercent:5});
 expect(new LatencyV1().report().tiers.view).toEqual({passes:0,lastMs:null,dutyPercent:null});
});

test("the directory table names the root and the directories up to three levels deep as shallow",()=>{
 const table=new DirectoryTableV1(new ReplicaBookV1());
 for(const path of ["","a","a/b","a/b/c","a/b/c/d","x/y/z/w/v"])table.set(path,1);
 expect(table.shallow().sort()).toEqual(["","a","a/b","a/b/c"]);
 table.delete("a/b");
 expect(table.shallow().sort()).toEqual(["","a","a/b/c"]);
});

test("a hook payload file is parsed by the daemon side, even when the payload is far above the hint limit, and the shell command writes exactly such a file",async()=>{
 const root=temp("hookfile"),directory=await ensureHintsV1(root);
 const payload=JSON.stringify({hook_event_name:"PostToolUse",tool_name:"Write",tool_input:{file_path:join(root,"big","new.ts"),content:"x".repeat(hintBytesLimitV1*2)}});
 expect(payload.length).toBeGreaterThan(hintBytesLimitV1);expect(payload.length).toBeLessThan(hookBytesLimitV1);
 writeFileSync(join(directory,"one.hook"),payload);
 writeFileSync(join(directory,"two.hook"),"{not json");
 writeFileSync(join(directory,"three.hook"),JSON.stringify({tool_input:{notebook_path:"n/b.ipynb"}}));
 expect((await readAndAcknowledge(root)).sort()).toEqual(["big/new.ts","n/b.ipynb"]);
 expect(readdirSync(directory)).toEqual([]);
 if(process.platform==="win32")return;
 const run=(input:string,project:string)=>Bun.spawnSync(["bash","-c",hookCommandV1],{stdin:Buffer.from(input),env:{...process.env,CLAUDE_PROJECT_DIR:project},stdout:"pipe",stderr:"pipe"});
 const first=run(JSON.stringify({tool_input:{file_path:join(root,"sh","a b.ts")}}),root);
 expect(first.exitCode).toBe(0);expect(first.stderr.toString()).toBe("");
 expect(readdirSync(directory).filter(name=>name.endsWith(".hook"))).toHaveLength(1);
 expect(readdirSync(directory).filter(name=>name.startsWith("."))).toEqual([]);
 expect(await readAndAcknowledge(root)).toEqual(["sh/a b.ts"]);
 expect(run("anything",temp("nodir")).exitCode).toBe(0);
 expect(run("",root).exitCode).toBe(0);
 expect(await readAndAcknowledge(root)).toEqual([]);
});

test("the checked-in project settings register the hook command of the tiers module for every file-writing tool",()=>{
 let directory=import.meta.dirname;
 while(!existsSync(join(directory,"🧰️framework"))&&join(directory,"..")!==directory)directory=join(directory,"..");
 const file=join(directory,".claude","settings.json");
 if(!existsSync(file))return;
 const settings=JSON.parse(readFileSync(file,"utf8")) as {hooks:{PostToolUse:{matcher:string;hooks:Record<string,unknown>[]}[]}};
 const entry=settings.hooks.PostToolUse.find(item=>item.matcher==="Write|Edit|MultiEdit|NotebookEdit")!;
 expect(entry.hooks[0]).toMatchObject({type:"command",command:hookCommandV1,shell:"bash",async:true});
});

for(const row of fixture.scanOrders)test(`scan order vector: ${row.name}`,()=>{
 const mtimeOf=(id:number):number=>row.mtimes[id]!,order=recencyOrderV1(row.ids,mtimeOf);
 expect([...order]).toEqual(row.order);
 for(const resume of row.resumes)expect(scanResumeV1(order,mtimeOf,(resume.cursor??undefined) as ScanCursorV1|undefined,resume.now,resume.maxAgeMs),JSON.stringify(resume)).toBe(resume.expect);
 for(const cut of row.cursorAt)expect<unknown>(scanCursorAtV1(order,mtimeOf,cut.done,cut.startedMs)??null).toEqual(cut.expect);
});

for(const row of fixture.cursorTexts)test(`scan cursor text vector: ${row.name}`,()=>{
 const got=decodeScanCursorV1(row.text);
 expect<unknown>(got??null).toEqual(row.expect);
 if(got!==undefined)expect(decodeScanCursorV1(encodeScanCursorV1(got))).toEqual(got);
});

test("a pass interrupted at every position resumes exactly behind the files it covered, also after those files were edited",()=>{
 const base=[50,10,40,40,30,20,60,10],ids=[0,1,2,3,4,5,6,7];
 for(let done=0;done<=ids.length;done++){
  const mtimes=[...base],mtimeOf=(id:number):number=>mtimes[id]!,order=recencyOrderV1(ids,mtimeOf),cursor=scanCursorAtV1(order,mtimeOf,done,1000);
  expect(scanResumeV1(order,mtimeOf,cursor,1001,5000)).toBe(done);
  for(const id of order.slice(0,done))mtimes[id]=1_000_000+id;
  expect(scanResumeV1(recencyOrderV1(ids,mtimeOf),mtimeOf,cursor,1001,5000)).toBe(done);
 }
});

for(const row of fixture.recentDirectories)test(`recent directories vector: ${row.name}`,()=>{
 expect(recentDirectoriesV1(row.rows,row.sinceMs,row.fileLimit,row.dirLimit)).toEqual(row.expect);
});

for(const row of fixture.eventSources)test(`event source vector: ${row.name}`,()=>{
 let state=eventSourceStartV1(row.steps[0]!.now);
 for(const step of row.steps){
  const moved=eventSourceStepV1(state,step.now,step.seenMs);
  state=moved.next;
  expect<unknown>({state:state.state,misses:state.misses,probe:moved.probe},`at ${step.now}`).toEqual({state:step.state,misses:step.misses,probe:step.probe});
 }
});

for(const row of fixture.eventDaemons)test(`event daemon vector: ${row.name}`,()=>{
 let known:EventDaemonGenerationV1|null=null;
 for(const [index,step] of row.steps.entries()){
  const moved=eventDaemonStepV1(known,eventDaemonGenerationV1(step.listing,EVENT_DAEMON_POLICY_V1.program));
  known=moved.next;
  expect<unknown>({pid:known?.pid??null,restarted:moved.restarted},`step ${index}`).toEqual({pid:step.pid,restarted:step.restarted});
 }
});

test("a directory pass resumes behind the member it stopped at only while the learnt order is the same",()=>{
 const book=new ReplicaBookV1(),table=new DirectoryTableV1(book);
 for(const name of ["","a","a/b","c","c/d"])table.set(name,1);
 table.begin();table.next();table.next();table.next();
 const stop=table.position();
 expect(stop.position).toBe(3);
 const again=new DirectoryTableV1(book);
 for(const name of ["","a","a/b","c","c/d","e"])again.set(name,1);
 again.begin();
 expect(again.resume(stop.position,stop.lastId)).toBe(true);
 expect(again.nameAt(again.next())).toBe("c");
 const other=new DirectoryTableV1(book);
 for(const name of ["","c","a","a/b"])other.set(name,1);
 other.begin();
 expect(other.resume(stop.position,stop.lastId)).toBe(false);
 expect(other.nameAt(other.next())).toBe("");
 expect(again.resume(0,-1)).toBe(false);
});

for(const row of fixture.publishSplits)test(`publish split vector: ${row.name}`,()=>{
 expect(publishSplitV1(row.paths,row.cap)).toEqual({take:row.take,rest:row.rest});
});

for(const row of fixture.echoReverts)test(`echo revert vector: ${row.name}`,()=>{
 expect(echoRevertVerdictV1(row.record,row.sha256,row.writeMs,row.nowMs,row.windowSeconds,row.held)).toBe((row.verdict) as never);
});

for(const row of fixture.staleBases)test(`stale base vector: ${row.name}`,()=>{
 expect(staleBaseVerdictV1(row.baseHlcMs,row.mtimeMs,row.slackSeconds,row.floorMilliseconds)).toBe((row.verdict) as never);
});

for(const row of fixture.staleContents)test(`stale content vector: ${row.name}`,()=>{
 expect(staleContentVerdictV1(row.earlier,row.predecessor,row.sha256,row.headSha256,row.base)).toBe((row.verdict) as never);
});

for(const row of fixture.ringVerdicts)test(`ring vector: ${row.name}`,()=>{
 expect(ringVerdictV1(row.ring,row.head,row.sha256,row.base)).toBe((row.verdict) as never);
});

test("the policy row of a clash is head-stays: last writer wins per path",()=>{expect(KEPT_CLASH_POLICY_V1.olderLocalEdit).toBe("head-stays");});

for(const row of fixture.keptBursts)test(`kept burst vector: ${row.name}`,()=>{
 expect(keptBurstV1(row.stampsMs,row.reapplied,KEPT_CLASH_POLICY_V1.burstFiles,KEPT_CLASH_POLICY_V1.burstWindowSeconds,(row as {own?:boolean[]}).own)).toEqual(row.members);
});

for(const row of fixture.putBases)test(`put base vector: ${row.name}`,()=>{
 expect(putBaseVerdictV1(row.head as never,row.baseGiven,row.sameContent,row.headOwn,row.keptRow,row.sawDelete)).toBe(row.verdict as never);
});

for(const row of fixture.runContinuities)test(`run continuity vector: ${row.name}`,()=>{
 expect(appliedRunContinuousV1(row.seenMs,row.watchingSinceMs,row.jumpMs)).toBe(row.continuous);
});

for(const row of fixture.keptReapplies)test(`kept reapply vector: ${row.name}`,()=>{
 expect(keptReapplyV1(row.journal,row.origin,row.sha256,row.mode as never)).toBe(row.reapplied);
 expect(KEPT_CLASH_POLICY_V1.reapplyMode).toBe("own-only");
});

for(const row of fixture.keptClashes)test(`kept clash vector: ${row.name}`,()=>{
 expect(keptClashVerdictV1(row.merge as never,row.applied as never,row.known as never,row.burst,row.older,row.olderPolicy as never)).toBe(row.verdict as never);
});

for(const row of fixture.replays)test(`replay vector: ${row.name}`,()=>{
 expect(replayVerdictV1(row.base,row.head as never,row.git as never)).toBe(row.verdict as never);
});

for(const row of fixture.keptEdits)test(`kept edit vector: ${row.name}`,()=>{
 expect(keptEditVerdictV1(row.headOrigin,row.origin,row.headMs,row.firstSeenMs,row.mtimeMs,row.sameContent,STALE_BASE_POLICY_V1.slackSeconds,STALE_BASE_POLICY_V1.floorMilliseconds)).toBe(row.verdict as never);
});

for(const row of fixture.fileBeforeApplies)test(`file before apply vector: ${row.name}`,()=>{
 expect(fileBeforeApplyV1(row.headOrigin,row.origin,row.headMs,row.rowMtimeMs,row.mtimeMs)).toBe(row.verdict);
});

for(const row of fixture.contentFirstSeen)test(`content run vector: ${row.name}`,()=>{
 expect(contentFirstSeenV1(row.journal,row.sha256)).toBe(row.start);
 const from=(hlc:string):number=>Number(hlc.split("-")[0]);
 const moment=Math.min(row.start===null?Infinity:from(row.start),from(row.baseHlc));
 expect(staleBaseVerdictV1(moment,row.mtimeMs,STALE_BASE_POLICY_V1.slackSeconds,STALE_BASE_POLICY_V1.floorMilliseconds)).toBe(row.verdict as never);
});

for(const row of fixture.publishBases)test(`publish base vector: ${row.name}`,()=>{
 expect(publishBaseVerdictV1(row.head,row.base,row.sha256,row.earlier,row.headApplied,row.fileBeforeHead,row.merge as never)).toBe((row.verdict) as never);
});

for(const row of fixture.blindPuts)test(`blind put vector: ${row.name}`,()=>{
 expect(blindPutVerdictV1(row.journal,row.sha256,row.base,row.executable)).toBe((row.verdict) as never);
});

for(const row of fixture.staleWriters)test(`stale writer vector: ${row.name}`,()=>{
 expect(row.graceSeconds).toBe(STALE_WRITER_POLICY_V1.graceSeconds);
 expect(staleWriterVerdictV1(row.ring,row.head,row.sha256,row.base,row.headAgeSeconds,row.graceSeconds)).toBe((row.verdict) as never);
});

test("the ancestry policy is bounded by the schema",()=>{
 expect(ANCESTRY_POLICY_V1).toEqual({enabled:true,maxCommits:256,paths:4096,refs:["refs/heads/main","HEAD"]});
});

for(const row of fixture.ancestorPuts)test(`ancestry vector: ${row.name}`,()=>{
 expect(ancestorPutVerdictV1(row.head,row.sha256,row.base,row.blob,new Set(row.ancestors),row.reassert)).toBe((row.verdict) as never);
});

for(const row of fixture.gitBlobs)test(`git blob vector: ${row.name}`,async()=>{
 const bytes=new TextEncoder().encode(row.text),file=join(temp("blob"),"content");
 writeFileSync(file,bytes);
 expect(gitBlobIdV1(bytes)).toBe(row.blob);
 expect(await gitBlobIdOfFileV1(file)).toBe(row.blob);
});

test("the re-judge policy is bounded by the schema",()=>{
 expect(REJUDGE_POLICY_V1).toEqual({waitMilliseconds:600000,passPauseMilliseconds:300000,paths:1024});
});

for(const row of fixture.rejudgeVerdicts)test(`rejudge vector: ${row.name}`,()=>{
 const got=rejudgeVerdictV1(row.headHlc,row.headPresent,row.waitedMs,row.candidates);
 expect(got.verdict).toBe(row.verdict as typeof got.verdict);
 expect(got.verdict==="adopt"?got.hlc:null).toBe(row.adopt);
});

for(const row of fixture.lineageRelations)test(`lineage relation vector: ${row.name}`,()=>{
 expect(lineageRelationV1(row.chain,row.applied,row.base)).toBe(row.relation as never);
});

for(const row of fixture.baseGuards)test(`base guard vector: ${row.name}`,()=>{
 expect(baseGuardVerdictV1(row.local,row.applied,row.base,row.incoming,row.relation as never,row.published,row.staleTree)).toBe(row.verdict as never);
});

for(const row of fixture.setVerdicts)test(`set verdict vector: ${row.name}`,()=>{
 expect(setVerdictV1(row,fixture.setLimits)).toBe(row.verdict as never);
});

for(const row of fixture.setPlans)test(`set plan vector: ${row.name}`,()=>{
 expect(setPlanV1(row.files,fixture.setLimits)).toEqual({sets:row.sets,unmarked:row.unmarked});
});

test("the change set policy of the schema is the one the vectors are written for, but for the plan limits",()=>{
 expect(SET_POLICY_V1.waitSeconds).toBe(fixture.setLimits.waitSeconds);
 expect(SET_POLICY_V1.abandonSeconds).toBe(fixture.setLimits.abandonSeconds);
 expect(SET_POLICY_V1.horizonSeconds).toBe(fixture.setLimits.horizonSeconds);
 expect(SET_POLICY_V1.minMembers).toBe(fixture.setLimits.minMembers);
});

for(const row of fixture.rebaselineEdits)test(`rebaseline edit vector: ${row.name}`,()=>{
 expect(rebaselineEditVerdictV1(row.markerAtMs,row.mtimeMs,row.applied,row.headHlc,row.published)).toBe(row.verdict as never);
});

for(const row of fixture.rebaselineVerdicts)test(`rebaseline vector: ${row.name}`,()=>{
 expect(rebaselineVerdictV1(row.active,row.caughtUp,row.head as never,row.same)).toBe((row.verdict) as never);
});

for(const row of fixture.publishGrounds)test(`publish ground vector: ${row.name}`,()=>{
 expect(publishGroundVerdictV1(row.sealed,row.basis as never,row.manifestRows,row.missing,row.extra,row.files)).toBe(row.reason as never);
});

for(const row of fixture.driftAudits)test(`drift audit vector: ${row.name}`,()=>{
 expect(driftAuditVerdictV1(row.same,row.pending,row.held,row.ageSeconds,row.quietSeconds)).toBe(row.verdict as never);
});

for(const row of fixture.driftAuditStarves)test(`drift audit starve vector: ${row.name}`,()=>{
 expect(driftAuditStarvedV1(row.lastMs,row.nowMs,row.starveSeconds)).toBe(row.verdict as never);
});

for(const row of fixture.heldBatches)test(`held batch vector: ${row.name}`,()=>{
 expect(heldBatchReleasedV1(path=>(row.heads as Record<string,string>)[path]??null,row.events as never)).toEqual(row.released);
});

for(const row of fixture.driftAuditDues)test(`drift audit cadence vector: ${row.name}`,()=>{
 expect(driftAuditDueV1(row.startedMs,row.running,row.nowMs,row.cycleSeconds)).toBe(row.verdict as never);
});

for(const row of fixture.staleHoldReleases)test(`stale hold release vector: ${row.name}`,()=>{
 expect(staleHoldReleaseVerdictV1(row.ageSeconds,row.rebaselining,row.releaseSeconds)).toBe(row.verdict as never);
});

test("the drift audit policy is the declared one",()=>{
 expect(DRIFT_AUDIT_POLICY_V1.sliceFiles).toBeGreaterThan(0);
 expect(DRIFT_AUDIT_POLICY_V1.sliceMilliseconds).toBeLessThanOrEqual(1000);
});

for(const row of fixture.registerLagVerdicts)test(`register lag vector: ${row.name}`,()=>{
 expect(registerLagVerdictV1(row.manifestLive,row.files,row.queue)).toBe((row.verdict) as never);
});

for(const row of fixture.liftResyncVerdicts)test(`lift resync vector: ${row.name}`,()=>{
 expect(liftResyncVerdictV1(row.record,row.done)).toBe((row.verdict) as never);
});

for(const row of fixture.jumpVerdicts)test(`jump vector: ${row.name}`,()=>{
 expect(jumpPublishVerdictV1(row.jumpMs,row.mtimeMs)).toBe((row.verdict) as never);
});

for(const row of fixture.absentHeads)test(`absent head vector: ${row.name}`,()=>{
 expect(absentHeadVerdictV1(row.operation as "put",row.admitted,row.blobPresent)).toBe((row.verdict) as never);
});

for(const row of fixture.releaseVerdicts)test(`release vector: ${row.name}`,()=>{
 expect(heldReleaseVerdictV1(row.ring,row.head,row.sha256,row.base,row.chain)).toBe((row.verdict) as never);
});

test("the ring is bounded by the schema policy and pushes newest last",()=>{
 expect(RECENT_HASH_RING_POLICY_V1).toEqual({depth:12,paths:100000,saved:20000,saveSeconds:30});
 expect(ringPushV1(["a","b"],"b",3)).toEqual(["a","b"]);
 expect(ringPushV1(["a","b","c"],"d",3)).toEqual(["b","c","d"]);
});

test("stale base slack comes from the schema",()=>{expect(STALE_BASE_POLICY_V1.slackSeconds).toBe(120);expect(STALE_BASE_POLICY_V1.floorMilliseconds).toBe(1775575189000);});

test("echo revert window comes from the schema",()=>{expect(ECHO_REVERT_POLICY_V1.windowSeconds).toBe(120);});

for(const row of fixture.publishGates)test(`publish gate vector: ${row.name}`,()=>{
 expect(publishGateVerdictV1(row.observation as PublishObservationV1,row.floor,(row as {wasHeld?:boolean}).wasHeld??false,(row as {fallback?:boolean}).fallback??false)).toEqual({admit:row.admit,reason:row.reason as never});
});

for(const row of fixture.retiredPuts)test(`retired put vector: ${row.name}`,()=>{
 expect(retiredPutVerdictV1(row.retirement,row.hlc,row.pathHadHead)).toEqual({admit:row.admit,reason:row.reason as never});
});
for(const row of fixture.heldPuts)test(`held put vector: ${row.name}`,()=>{
 expect(heldPutVerdictV1(row.heldHlc,row.heldSha256,row.head)).toBe(row.verdict as never);
 expect(heldFastForwardV1(row.base,row.headAtHold)).toBe(row.fastForward);
});

/** 🎣️ The set-gate verdict a vector names; any other word is a malformed vector. */
const gateVerdictOfV1=(word:string):ReturnType<typeof setGateVerdictV1>=>{if(word==="none"||word==="veto"||word==="pass")return word;throw Error("Closed set-gate verdict required: "+word);};
/** 🎣️ The incoming fate a vector names; any other word is a malformed vector. */
const incomingFateOfV1=(word:string):ReturnType<typeof incomingFateV1>=>{if(word==="apply"||word==="lost-apply"||word==="merge-or-hold")return word;throw Error("Closed incoming fate required: "+word);};

for(const row of fixture.setGateRecords)test(`set gate vector: ${row.name}`,()=>{
 expect(setGateVerdictV1(row.text,row.required)).toBe(gateVerdictOfV1(row.verdict));
});

for(const row of fixture.incomingFates)test(`incoming fate vector: ${row.name}`,()=>{
 expect(incomingFateV1(row.differs,row.same,row.base,row.older)).toBe(incomingFateOfV1(row.fate));
});

for(const row of fixture.contentOrders)test(`content order vector: ${row.name}`,()=>{
 expect(contentOrderV1(row.puts as [string,string|null][],row.headHlc,row.sha256)).toBe(row.order);
});
for(const row of fixture.unprovenReverts)test(`unproven revert vector: ${row.name}`,()=>{
 expect(unprovenRevertIsStaleV1(row.head,row.sha256,row.known,row.row,row.fileMtimeMs,row.resumed)).toBe(row.stale);
});

for(const row of fixture.unpublishedEdits)test(`unpublished edit vector: ${row.name}`,()=>{
 expect<string>(unpublishedEditVerdictV1(row.local,row.winner,row.winnerMs,row.localMtimeMs,row.firstSeenMs,row.nowMs,row.boundMs)).toBe(row.verdict);
});

test("the unpublished edit bound of the vectors is the bound of the policy and a bound is never zero",()=>{
 for(const row of fixture.unpublishedEdits)expect(row.boundMs).toBe(UNPUBLISHED_EDIT_POLICY_V1.boundMilliseconds);
 expect(UNPUBLISHED_EDIT_POLICY_V1.boundMilliseconds).toBeGreaterThan(0);
 expect(UNPUBLISHED_EDIT_POLICY_V1.repeatMilliseconds).toBeGreaterThanOrEqual(UNPUBLISHED_EDIT_POLICY_V1.boundMilliseconds);
});

for(const row of fixture.probationPuts)test(`probation put vector: ${row.name}`,()=>{
 expect(probationPutVerdictV1(row.retirement,row.nowMs,row.hlc,row.head,row.sha256,row.base,row.baseHeld,(row as {guarded?:boolean}).guarded??false)).toEqual({admit:row.admit,reason:row.reason as never});
});
for(const row of fixture.breachAuthority)test(`breach authority vector: ${row.name}`,()=>{
 expect(breachAuthorityVerdictV1(row.retired,row.syncComplete)).toEqual({authority:row.authority,reason:row.reason as never});
});
for(const row of fixture.retirementWatch)test(`retirement watch vector: ${row.name}`,()=>{
 expect(retirementWatchVerdictV1(row.record,row.attestation,row.head,row.nowMs)).toEqual({expect:row.expect as never,reason:row.reason as never});
});
test("every reason of the lift verdict has an English and a German text, and every vector reason is one of them",()=>{
 const reasons=schema.definitions.RetirementWatchCase.properties.reason.enum;
 expect(Object.keys(LIFT_REASON_TEXTS_V1).sort()).toEqual([...reasons].sort());
 for(const reason of reasons){expect(LIFT_REASON_TEXTS_V1[reason as keyof typeof LIFT_REASON_TEXTS_V1].en.length).toBeGreaterThan(8);expect(LIFT_REASON_TEXTS_V1[reason as keyof typeof LIFT_REASON_TEXTS_V1].de.length).toBeGreaterThan(8);}
 for(const row of fixture.retirementWatch)expect(reasons).toContain(row.reason);
});
test("the retirement policy comes from the schema",()=>{expect(RETIREMENT_POLICY_V1.incomingAtMost).toBe(200);expect(RETIREMENT_POLICY_V1.probationMilliseconds).toBe(3_600_000);});
for(const row of fixture.newPathPuts)test(`new path put vector: ${row.name}`,()=>{
 expect(newPathPutVerdictV1(row.held,row.head,row.tombstone)).toEqual({publish:row.publish,reason:row.reason as never});
});


test("the publish floor comes from the schema and the code attests at least the floor",()=>{
 expect(PUBLISH_FLOOR_POLICY_V1.minimumPublishCode).toBe(3);
 expect(PUBLISH_FLOOR_POLICY_V1.currentPublishCode).toBeGreaterThanOrEqual(PUBLISH_FLOOR_POLICY_V1.minimumPublishCode);
});

test("while the daemon runs fallback code the publish gate also holds an origin that attests nothing, level 0 stays held and an attested level stays admitted",()=>{
 expect(publishGateVerdictV1({state:"missing"},1)).toEqual({admit:true,reason:"missing"});
 expect(publishGateVerdictV1({state:"missing"},1,false,true)).toEqual({admit:false,reason:"missing"});
 expect(publishGateVerdictV1({state:"attested",level:null},1,false,true)).toEqual({admit:false,reason:"below"});
 expect(publishGateVerdictV1({state:"attested",level:2},1,false,true)).toEqual({admit:true,reason:"ok"});
 expect(publishGateVerdictV1({state:"unreadable"},1,true,true)).toEqual({admit:false,reason:"unreadable"});
 for(const source of ["last-good","snapshot","store"])expect(fallbackCodeV1({SEMIO_FLEET_BOOT_SOURCE:source})).toBe(true);
 for(const source of ["worktree",undefined,""])expect(fallbackCodeV1({SEMIO_FLEET_BOOT_SOURCE:source})).toBe(false);
});

test("the open set vectors hold and every record in them is valid against the schema",async()=>{
 const vectors=(await import("./🧫️fixtures/🧳️open-sets.json",{with:{type:"json"}})).default,{openSetRecordV1,openSetHeldV1}=await import("../🟦️.ts");
 const check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/OpenSetRecord"});
 for(const row of vectors.records){
  const got=openSetRecordV1(row.open??undefined,row.events as [string,string][],row.waiting,row.held,path=>(row.differing as string[]).includes(path));
  expect(got??null,row.name).toEqual(row.expected as never);
  if(got!==undefined)expect(check(got),row.name).toBe(true);
 }
 for(const row of vectors.holds)expect(openSetHeldV1(row.record as never,row.released,row.queued as [string,string][]),row.name).toEqual(row.expected);
});
