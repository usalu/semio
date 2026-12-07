/** 📜️ Contract: every `repo` run keeps its output and log centrally on the machine under its run id, outside the replicated worktree; a ticket holds only a reference; old finished runs are removed by the bound, never a run whose process lives.
 * @see ../🧬️schema/🔣️.json */
import{afterEach,expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{once}from"node:events";
import{existsSync,mkdtempSync,mkdirSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};
import{RUN_RECORD_POLICY_V1,finishRunFromEnvironmentV1,finishRunV1,projectRunOutcomeV1,readRunRecordV1,runDirectoryV1,runIdV1,runsDirectoryV1,selectRunRecordsV1,startRunV1,type RunEntryV1}from"../🟦️.ts";
import{MACHINE_STATE_PROTOCOL_V1}from"../../🏠️machine-state/🟦️.ts";

const variable=MACHINE_STATE_PROTOCOL_V1.environment,saved=process.env[variable],roots:string[]=[];
afterEach(()=>{if(saved===undefined)delete process.env[variable];else process.env[variable]=saved;for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});
const temporary=(prefix:string)=>{const root=mkdtempSync(join(tmpdir(),prefix));roots.push(root);return root;};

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
  expect(runsDirectoryV1(root),JSON.stringify(row)).toBe(join(area,row.expected));
  const run=startRunV1(root,{command:"repo tools verify rust"});
  expect(readRunRecordV1(run.directory)?.state).toBe("running");
  if(row.markers)expect(readdirSync(root)).toEqual(before);
 }
});

test("every selection vector holds",()=>{
 for(const row of fixture.selections)expect(selectRunRecordsV1(row.entries as readonly RunEntryV1[],row.nowMs,row.bound,pid=>(row.alive as readonly number[]).includes(pid)?"unknown":"gone"),row.name).toEqual([...row.removed].sort());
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
 expect(readRunRecordV1(run.directory)).toMatchObject({state:"finished",exitCode:3,finishedAtMs:1796000005000});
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
 expect(finishRunFromEnvironmentV1(environment,7,4242)).toContain("exit code 7");expect(readRunRecordV1(run.directory)).toMatchObject({state:"finished",exitCode:7});
 expect(finishRunFromEnvironmentV1(environment,0,4242)).toBeUndefined();expect(finishRunFromEnvironmentV1({},0)).toBeUndefined();
});
