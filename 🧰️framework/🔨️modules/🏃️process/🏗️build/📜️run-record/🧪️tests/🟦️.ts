/** 📜️ Contract: every `repo` run keeps its output and log centrally on the machine under its run id, outside the replicated worktree; a ticket holds only a reference; old finished runs are removed by the bound, never a run whose process lives.
 * @see ../🧬️schema/🔣️.json */
import{afterEach,expect,spyOn,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{once}from"node:events";
import{existsSync,mkdtempSync,mkdirSync,readFileSync,readdirSync,realpathSync,rmSync,truncateSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};
import activeClaims from"./active-claims.json"with{type:"json"};
import failureStream from"./🧫️fixtures/failure-stream.json"with{type:"json"};
import{RUN_RECORD_POLICY_V1,finishRunFromEnvironmentV1,finishRunV1,abandonRunDirectoryV1,firstFailureV1,firstFailureTextV1,listRunsV1,projectRunOutcomeV1,readRunRecordV1,reapAbandonedRunsV1,runAbandonReasonV1,runDirectoryV1,runFirstFailureV1,runIdV1,runsDirectoryV1,selectRunRecordsV1,startRunV1,type RunEntryV1}from"../🟦️.ts";
import{MACHINE_STATE_PROTOCOL_V1}from"../../🏠️machine-state/🟦️.ts";

const variable=MACHINE_STATE_PROTOCOL_V1.environment,saved=process.env[variable],roots:string[]=[];
afterEach(()=>{if(saved===undefined)delete process.env[variable];else process.env[variable]=saved;for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});
const temporary=(prefix:string)=>{const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),prefix));roots.push(root);return root;};

test("every id vector holds",()=>{
 for(const row of fixture.ids)expect(runIdV1(row.atMs,row.pid,row.random)).toBe(row.id);
 expect(()=>runIdV1(0,0,"aaaaaa")).toThrow();expect(()=>runIdV1(0,1,"AAAAAA")).toThrow();
});

test("checkout runs route to the machine without changing sealed source",()=>{
 for(const row of fixture.routing){
  const area=realpathSync(temporary("rec-")),root=join(area,row.root);
  mkdirSync(root,{recursive:true});
  if(row.markers)for(const name of [".snapshot.json",".snapshot.rows"])writeFileSync(join(root,name),"sealed");
  if(row.state===null)delete process.env[variable];
  else process.env[variable]=row.state==="relative"?row.state:join(area,row.state);
  const before=readdirSync(root);
  const exceeds=(process.env[variable]?.length??0)>MACHINE_STATE_PROTOCOL_V1.maximumDirectoryCharacters;
  const expected=exceeds&&"expectedWhenDeclarationExceedsBudget" in row?row.expectedWhenDeclarationExceedsBudget:row.expected;
  expect(runsDirectoryV1(root),JSON.stringify(row)).toBe(join(area,expected));
  const run=startRunV1(root,{command:"repo tools verify rust"});
  expect(readRunRecordV1(run.directory)?.state).toBe("running");
  if(row.markers)expect(readdirSync(root)).toEqual(before);
 }
});

test("every selection vector holds",()=>{
 for(const row of fixture.selections)expect(selectRunRecordsV1(row.entries as readonly RunEntryV1[],row.nowMs,row.bound,pid=>(row.alive as readonly number[]).includes(pid)?"unknown":"gone",0,new Set(row.referenced??[])),row.name).toEqual([...row.removed].sort());
});

test("run observation preserves unknown exit and distinguishes lost ownership",()=>{
 for(const row of fixture.outcomes)expect(projectRunOutcomeV1(row.record as Parameters<typeof projectRunOutcomeV1>[0],()=>row.birth as number|"gone"|"unknown",row.bootAtMs),row.name).toBe(row.outcome as ReturnType<typeof projectRunOutcomeV1>);
});

test("a real child disappears without rewriting the run's evidence or inventing an exit",async()=>{
 delete process.env[variable];
 const root=temporary("run-record-child-"),child=spawn(process.execPath,["-e","setInterval(()=>{},1000)"]);
 await once(child,"spawn");
 const exit=once(child,"exit");
 try{
  const run=startRunV1(root,{command:"repo run fixture:build",pid:child.pid!,random:()=>"aaaaaa"});
  const file=join(run.directory,"run.json"),before=readFileSync(file),record=readRunRecordV1(run.directory)!;
  expect(projectRunOutcomeV1(record)).toBe("unverified");
  child.kill();await exit;
  expect(projectRunOutcomeV1(record)).toBe("lost");
  expect(readFileSync(file)).toEqual(before);
  expect(record.exitCode).toBeUndefined();
 }finally{if(child.exitCode===null&&child.signalCode===null)child.kill();await exit;}
});

test("the independent Python oracle reaches the same verdicts",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stderr).toBe("");expect(run.stdout).toContain(" 0 mismatches");expect(run.status).toBe(0);
});

test("a run keeps its output below the machine state by run id, prints the id and the path in both languages and closes with its exit code",()=>{
 delete process.env[variable];
 const root=temporary("run-record-"),run=startRunV1(root,{command:"repo run a:b",pid:4242,now:()=>1796000000123,random:()=>"k3j9x1"});
 expect(run.id).toBe("20261130T005320123Z-4242-k3j9x1");
 expect(run.directory).toBe(join(root,".cache","f","runs",run.id));expect(run.directory).toBe(runDirectoryV1(root,run.id));
 expect(run.outputPath).toBe(join(run.directory,"output.log"));expect(existsSync(run.outputPath)).toBe(true);
 expect(run.reference).toContain(run.id);expect(run.reference).toContain(run.directory);expect(run.reference).toContain(" / ");expect(run.reference).toContain("Lauf ");
 expect(readRunRecordV1(run.directory)).toEqual({version:1,id:run.id,command:"repo run a:b",pid:4242,startedAtMs:1796000000123,state:"running"});
 const line=finishRunV1(root,run.id,{exitCode:3,now:()=>1796000005000});
 expect(line).toContain("exit code 3");expect(line).toContain("Exit-Code 3");
 expect(readRunRecordV1(run.directory)).toMatchObject({state:"failed",exitCode:3,finishedAtMs:1796000005000});
 expect(finishRunV1(root,"20261130T005320123Z-1-aaaaaa",{exitCode:0})).toBeUndefined();
});

test("a declared machine state directory moves the runs there, and the ticket folder holds one reference line and no output",()=>{
 const state=temporary("run-record-state-"),root=temporary("run-record-root-"),ticket=join(root,"ticket");
 process.env[variable]=state;
 expect(runsDirectoryV1(root)).toBe(join(state,"f","runs"));
 const first=startRunV1(root,{command:"x",pid:7,now:()=>1000,random:()=>"aaaaaa",ticketFolder:ticket}),second=startRunV1(root,{command:"y",pid:7,now:()=>2000,random:()=>"bbbbbb",ticketFolder:ticket});
 expect(first.directory.startsWith(state)).toBe(true);expect(existsSync(join(root,".cache"))).toBe(false);
 expect(readdirSync(ticket)).toEqual(["🗑️generated"]);expect(readdirSync(join(ticket,"🗑️generated"))).toEqual(["run-references.jsonl"]);
 const lines=readFileSync(join(ticket,"🗑️generated","run-references.jsonl"),"utf8").trim().split("\n").map(row=>JSON.parse(row));
 expect(lines.map(row=>[row.id,row.path])).toEqual([[first.id,first.directory],[second.id,second.directory]]);
});

test("the process the launcher opened a run for closes it from the environment, a child that inherits the variables never does",()=>{
 delete process.env[variable];
 const root=temporary("run-record-env-"),run=startRunV1(root,{command:"repo run a:b",pid:4242,now:()=>1000,random:()=>"cccccc"}),environment={[RUN_RECORD_POLICY_V1.environmentDirectory]:run.directory,[RUN_RECORD_POLICY_V1.environmentId]:run.id};
 expect(finishRunFromEnvironmentV1(environment,0,4243)).toBeUndefined();expect(readRunRecordV1(run.directory)?.state).toBe("running");
 expect(finishRunFromEnvironmentV1(environment,7,4242)).toContain("exit code 7");expect(readRunRecordV1(run.directory)).toMatchObject({state:"failed",exitCode:7});
 expect(finishRunFromEnvironmentV1(environment,0,4242)).toBeUndefined();expect(finishRunFromEnvironmentV1({},0)).toBeUndefined();
});

test("a non-zero exit closes the record as failed and a zero exit as finished, and both count as settled",()=>{
 const root=temporary("run-record-failed-"),clean=startRunV1(root,{command:"repo run a:b",pid:4242,now:()=>1000,random:()=>"dddddd"}),broken=startRunV1(root,{command:"repo run a:c",pid:4243,now:()=>1000,random:()=>"eeeeee"});
 finishRunV1(root,clean.id,{exitCode:0,now:()=>2000});finishRunV1(root,broken.id,{exitCode:1,now:()=>2000});
 expect(readRunRecordV1(clean.directory)).toMatchObject({state:"finished",exitCode:0});expect(readRunRecordV1(broken.directory)).toMatchObject({state:"failed",exitCode:1});
 expect(projectRunOutcomeV1(readRunRecordV1(broken.directory)!)).toBe("finished");
});

test("a run that ends with exit 137 or 143 names the warden and its reason in both languages in the line and in the run output, and a plain failure or a kill nobody announced stays silent",()=>{
 delete process.env[variable];
 const root=temporary("run-record-warden-"),state=temporary("run-record-warden-state-"),cancelled=join(state,"warden","cancelled");mkdirSync(cancelled,{recursive:true});
 const record={version:1,pid:777,start:"s",kind:"cargo",owner:"cargo",command:"rustc",megabytes:2900,atMs:1796000004000,reason:"danger",ancestors:[1,4242]};
 writeFileSync(join(cancelled,"777.aaaaaaaa.json"),JSON.stringify(record));
 const opened=(pid:number,random:string)=>startRunV1(root,{command:"repo cargo",pid,now:()=>1796000000000,random:()=>random});
 const killed=opened(4242,"ffffff"),line=finishRunV1(root,killed.id,{exitCode:137,now:()=>1796000005000,wardenDirectory:state})!;
 for(const text of [line,readFileSync(killed.outputPath,"utf8")]){expect(text).toContain("exit code 137");expect(text).toContain("host warden");expect(text).toContain("Host-Wächter");expect(text).toContain("cargo pid 777");expect(text).toContain("critically short of memory");expect(text).toContain("kritisch wenig Speicher");}
 const terminated=opened(4242,"gggggg");expect(finishRunV1(root,terminated.id,{exitCode:143,now:()=>1796000005000,wardenDirectory:state})).toContain("host warden");
 const plain=opened(4242,"hhhhhh");expect(finishRunV1(root,plain.id,{exitCode:1,now:()=>1796000005000,wardenDirectory:state})).not.toContain("host warden");
 const stranger=opened(5000,"iiiiii");expect(finishRunV1(root,stranger.id,{exitCode:137,now:()=>1796000005000,wardenDirectory:state})).not.toContain("host warden");
 const early=startRunV1(root,{command:"repo cargo",pid:4242,now:()=>1796000009000,random:()=>"jjjjjj"});expect(finishRunV1(root,early.id,{exitCode:137,now:()=>1796000010000,wardenDirectory:state})).not.toContain("host warden");
});

test("streamed failures preserve the shared file log vectors across read boundaries",()=>{
 const file=join(temporary("failure-"),"output");
 for(const row of failureStream){
  if(row.mode!=="file")continue;
  const text=typeof row.text==="string"?Buffer.from(row.text,"utf8"):Buffer.from(row.text);
  const bytes=Buffer.concat([Buffer.alloc(row.repeatLeadingBytes??0,120),text]);
  const window=bytes.subarray(0,row.maximumBytes??bytes.length);
  for(const padding of [0,RUN_RECORD_POLICY_V1.failureReadChunkBytes-3]){
   writeFileSync(file,Buffer.concat([padding===0?Buffer.alloc(0):Buffer.from("x".repeat(padding-1)+"\n"),window]));
   expect(runFirstFailureV1(file)??null,row.name).toEqual(row.expected);
  }
 }
 const prefix="error: ";
 const filler="a".repeat(RUN_RECORD_POLICY_V1.failureReadChunkBytes-prefix.length-1);
 writeFileSync(file,prefix+filler+"🧬\n(fail) Unicode case [1ms]\n");
 expect(runFirstFailureV1(file)).toEqual({kind:"bun-test",task:"Unicode case",line:prefix+"a".repeat(293)});
 const lead="error: failed\n";
 const task="(fail) ";
 const gap=" ".repeat(RUN_RECORD_POLICY_V1.failureReadChunkBytes-lead.length-task.length-1);
 writeFileSync(file,lead+task+gap+"🧬 [1ms]\n");
 expect(runFirstFailureV1(file)).toEqual({kind:"bun-test",task:"🧬",line:"error: failed"});
 expect(runFirstFailureV1(file+".missing")).toBeUndefined();
});

test("resolved failure does not allocate the rest of the output prefix",()=>{
 const file=join(temporary("failure-bound-"),"output");
 const chunk=RUN_RECORD_POLICY_V1.failureReadChunkBytes;
 writeFileSync(file,"thread 'worker' panicked at x:\nfixture\n");
 truncateSync(file,chunk*2);
 const alloc=spyOn(Buffer,"alloc"),unsafe=spyOn(Buffer,"allocUnsafe");
 try{
  expect(runFirstFailureV1(file)).toEqual({kind:"panic",task:"worker",line:"thread 'worker' panicked at x: fixture"});
  const requests=[...alloc.mock.calls,...unsafe.mock.calls].map(([size])=>size);
  expect(Math.max(0,...requests)).toBeLessThanOrEqual(chunk);
 }finally{unsafe.mockRestore();alloc.mockRestore();}
});

test("streamed task whitespace is bounded without joining truncated names",()=>{
 const file=join(temporary("failure-padding-"),"output"),chunk=RUN_RECORD_POLICY_V1.failureReadChunkBytes,maximum=RUN_RECORD_POLICY_V1.failureLineMaximumBytes;
 writeFileSync(file,"error: failed\n(fail) "+" ".repeat(chunk*3)+"🧬 case [1ms]\n");
 expect(runFirstFailureV1(file)).toEqual({kind:"bun-test",task:"🧬 case",line:"error: failed"});
 writeFileSync(file,"error: failed\n(fail) "+"x".repeat(maximum*2)+"tail-marker [1ms]\n");
 const failure=runFirstFailureV1(file)!;
 expect(failure.task?.length).toBeLessThanOrEqual(maximum);
 expect(failure.task).not.toContain("tail-marker");
});

test("prefixed release diagnostics and admission refusals preserve their unit in a streamed log",()=>{
 const file=join(temporary("failure-attribution-"),"output");
 for(const row of fixture.failures.filter(row=>row.name==="unit-prefixed source diagnostic retains its own package across another unit admission refusal"||row.name==="terminal compiler admission keeps its capacity cause")){
  writeFileSync(file,row.lines.join("\n")+"\n");
  expect(runFirstFailureV1(file),row.name).toEqual(row.expected);
 }
});

test("every first-failure vector holds for cargo, tsc, bun test and panic output",()=>{
 for(const row of fixture.failures)expect(firstFailureV1(row.lines)??null,row.name).toEqual(row.expected);
 expect(firstFailureTextV1({kind:"cargo",task:"semio-a",line:"x"})).toBe("First failure (rustc) in semio-a: x / Erster Fehler (rustc) in semio-a: x");
 expect(firstFailureTextV1({kind:"compiler-admission",task:"semio-a",line:"fixture"})).toBe("First failure (compiler admission) in semio-a: fixture / Erster Fehler (Compiler-Zulassung) in semio-a: fixture");
 expect(firstFailureTextV1({kind:"bun-test",line:"error: boom"},"de")).toBe("Erster Fehler (bun test): error: boom");expect(firstFailureTextV1(undefined)).toBeUndefined();
});

test("every abandon vector holds",()=>{
 for(const row of fixture.abandons)expect(runAbandonReasonV1(row.record as Parameters<typeof runAbandonReasonV1>[0],()=>row.birth as number|"gone"|"unknown",row.bootAtMs),row.name).toBe((row.reason??undefined) as ReturnType<typeof runAbandonReasonV1>);
});

test("a stale running record becomes abandoned with its duration, output tail and first failure, a live owner is left running, and a listing finalizes before it shows",()=>{
 delete process.env[variable];
 const root=temporary("run-record-abandon-"),started=1796000000000;
 const open=(pid:number,random:string,log:string)=>{const run=startRunV1(root,{command:"repo cache gc --idle",pid,now:()=>started,random:()=>random});writeFileSync(run.outputPath,log);return run;};
 const dead=open(4001,"aaaaaa","scanning\n🧰️x/🟦️.ts(1,2): error TS2322: bad\nlast line\n"),alive=open(4002,"bbbbbb",""),reused=open(4003,"cccccc","");
 const table=(pid:number):number|"gone"=>pid===4001?"gone":pid===4002?started:started+600000;
 const settled=abandonRunDirectoryV1(dead.directory,{now:()=>started+90000,birth:table,bootAtMs:0})!;
 expect(settled).toMatchObject({state:"abandoned",reason:"owner-gone",durationMs:90000,finishedAtMs:started+90000,firstFailure:{kind:"tsc",task:"🧰️x/🟦️.ts"}});
 expect(settled.result).toEqual(["scanning","🧰️x/🟦️.ts(1,2): error TS2322: bad","last line"]);
 expect(readRunRecordV1(dead.directory)).toEqual(settled);expect(readFileSync(dead.outputPath,"utf8")).toContain("verwaist");
 expect(abandonRunDirectoryV1(dead.directory,{birth:table})).toBeUndefined();expect(abandonRunDirectoryV1(alive.directory,{birth:table})).toBeUndefined();
 const listed=listRunsV1(root,{now:()=>started+95000,birth:table,bootAtMs:0});
 expect(listed.map(row=>[row.pid,row.state])).toEqual([[4003,"abandoned"],[4002,"running"],[4001,"abandoned"]]);
 expect(readRunRecordV1(reused.directory)?.reason).toBe("pid-reused");
 expect(projectRunOutcomeV1(readRunRecordV1(dead.directory)!,()=>"unknown")).toBe("finished");
 const later=open(4004,"dddddd","");expect(reapAbandonedRunsV1(root,{now:()=>started+96000,birth:()=>"gone",bootAtMs:0}).map(row=>row.pid)).toEqual([]);
 expect(reapAbandonedRunsV1(root,{now:()=>started+96000+RUN_RECORD_POLICY_V1.reapIntervalMilliseconds,birth:()=>"gone",bootAtMs:0}).map(row=>row.pid)).toEqual([4004,4002]);
 expect(readRunRecordV1(later.directory)?.state).toBe("abandoned");
});

test("automatic run recovery visits active claims while a forced audit finds untracked runs",()=>{
 delete process.env[variable];
 const root=temporary("run-claims-"),started=1796000000000;
 const policy=RUN_RECORD_POLICY_V1,folder=join(runsDirectoryV1(root),policy.activeDirectory);
 const runs=new Map(activeClaims.records.map(row=>{
  const run=startRunV1(root,{command:"repo fixture",pid:row.pid,now:()=>started,random:()=>"abcdef"});
  const record=join(run.directory,policy.recordFile);
  if(row.state===null)rmSync(record);
  else if(row.state!=="running"||"recordMatches" in row&&row.recordMatches===false)
   writeFileSync(record,JSON.stringify({...readRunRecordV1(run.directory),state:row.state,...("recordMatches" in row&&row.recordMatches===false?{id:"foreign-record"}:{})}));
  if(!row.claim)rmSync(join(folder,run.id));
  return [row.id,run] as const;
 }));
 const birth=(pid:number)=>{
  const owner=activeClaims.records.find(row=>row.pid===pid)?.owner;
  return owner==="gone"?"gone":owner==="live"?started:"unknown";
 };
 for(const [force,column,expected] of [
  [false,"automatic",activeClaims.automaticAbandoned],
  [true,"forced",activeClaims.forcedAbandoned],
 ] as const){
  const recovery=reapAbandonedRunsV1(root,{now:()=>started+5000,birth,bootAtMs:0,force});
  expect(recovery.map(row=>[...runs].find(([,run])=>run.id===row.id)?.[0])).toEqual(expected);
  for(const row of activeClaims.records){
   const run=runs.get(row.id)!;
   expect(readRunRecordV1(run.directory)?.state??null,row.id).toBe(row[column]);
   expect(existsSync(join(folder,run.id)),row.id).toBe(row.claimAfter);
  }
 }
});

test("the real stale gc records of a run folder are abandoned by a real process table",async()=>{
 delete process.env[variable];
 const root=temporary("run-record-real-"),child=spawn(process.execPath,["-e","process.exit(0)"]);
 const pid=child.pid!;await once(child,"exit");
 const run=startRunV1(root,{command:"repo cache gc --idle",pid,random:()=>"eeeeee"});
 expect(listRunsV1(root).map(row=>row.state)).toEqual(["abandoned"]);expect(readRunRecordV1(run.directory)).toMatchObject({state:"abandoned",reason:"owner-gone"});
});

test("a process killed by a signal finalizes its own record with the signal, duration, result and first failure",async()=>{
 delete process.env[variable];
 const root=temporary("run-record-signal-"),run=startRunV1(root,{command:"repo run a:b"});
 const script=`import{finishRunOnSignalsV1}from${JSON.stringify(join(import.meta.dir,"..","🟦️.ts"))};import{appendFileSync}from"node:fs";
  appendFileSync(${JSON.stringify(run.outputPath)},"error: boom\\n");finishRunOnSignalsV1(process.env);console.log("ready");setInterval(()=>{},1000);`;
 const child=spawn(process.execPath,["-e",script],{env:{...process.env,[RUN_RECORD_POLICY_V1.environmentDirectory]:run.directory},stdio:["ignore","pipe","inherit"]});
 await once(child.stdout!,"data");
 writeFileSync(join(run.directory,"run.json"),JSON.stringify({...readRunRecordV1(run.directory),pid:child.pid}));
 const exit=once(child,"exit");child.kill("SIGTERM");const[,signal]=await exit;
 expect(signal).toBe("SIGTERM");
 expect(readRunRecordV1(run.directory)).toMatchObject({state:"failed",exitCode:143,signal:15,firstFailure:{kind:"bun-test",line:"error: boom"}});
 expect(typeof readRunRecordV1(run.directory)?.durationMs).toBe("number");expect(readRunRecordV1(run.directory)?.result).toContain("error: boom");
});
