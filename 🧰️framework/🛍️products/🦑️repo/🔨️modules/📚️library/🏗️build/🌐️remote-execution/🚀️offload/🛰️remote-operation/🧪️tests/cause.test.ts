/** 🩻️ Contract: every failed worker run returns its cause as data (the first failing test with its error, or why no test ran, or the signal or exit status of the child that ended, or the budget, or a cancel) and the end of its output, in both languages; the vectors equal an independent Python oracle and real child processes (a failing assertion, a test file that does not load, a child killed by a signal, more output than the limit).
 * @see ../🩻️cause/🟦️.ts, ./cause.py */
import{spawn,spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import{RemoteBoundedCaptureV1,remoteCauseV1,remoteDroppedMarkerV1,remoteExitCodeOfV1,remoteSignalOfV1}from"../🩻️cause/🟦️.ts";
import{remoteOperationProblemV1,remoteOperationTextV1}from"../📐️policy/🟦️.ts";
import{createRemoteOperationsV1}from"../👷️worker/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import rows from"./cause.json"with{type:"json"};

const cut={"g1-m01":{segment:2,bytes:50}},signal=new AbortController().signal,encode=(text:string)=>new TextEncoder().encode(text);
const request={version:1 as const,kind:"operation" as const,nonce:"2".repeat(32),operation:{id:"test-file",arguments:{paths:["a/🟦️.test.ts"]}},target:{kind:"worker" as const,name:"g1-m04"},cut,language:"en" as const,budget:{seconds:600,memoryMegabytes:3072}};
const worker=()=>createRemoteOperationsV1({root:"/checkout",replica:{origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["test"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},now:(()=>{let at=0;return()=>at+=1;})(),directory:"/nonexistent-remote-operations"});
const finished=async(streams:Record<string,unknown>)=>{const run=await worker().begin(request as never,signal) as unknown as {finish:(streams:unknown)=>Promise<{exitCode:number;stdout:Uint8Array}>};const done=await run.finish(streams);return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,any>;};
const scratch=mkdtempSync(join(tmpdir(),"cause-"));
const collect=(argv:readonly string[],limit=1<<20)=>new Promise<{exitCode:number;signal:string|null;stdout:string;stderr:string;out:RemoteBoundedCaptureV1;err:RemoteBoundedCaptureV1}>(done=>{
 const child=spawn(argv[0]!,argv.slice(1),{cwd:scratch,stdio:["ignore","pipe","pipe"]}),out=new RemoteBoundedCaptureV1(limit),err=new RemoteBoundedCaptureV1(limit);
 child.stdout.on("data",(chunk:Buffer)=>out.push(chunk));child.stderr.on("data",(chunk:Buffer)=>err.push(chunk));
 child.on("close",(code,received)=>done({exitCode:remoteExitCodeOfV1(code,received),signal:received,stdout:out.bytes(remoteDroppedMarkerV1).toString("utf8"),stderr:err.bytes(remoteDroppedMarkerV1).toString("utf8"),out,err}));
});

test("every vector gives its kind, signal, failing test and the words that name the cause, in both languages",()=>{
 for(const row of rows){
  const cause=remoteCauseV1(row.input as never);
  expect(cause.kind,row.name).toBe(row.expect.kind as typeof cause.kind);
  expect(cause.signal,row.name).toBe(row.expect.signal);
  expect(cause.test?.name,row.name).toBe((row.expect as {test?:string}).test);
  for(const word of (row.expect as {mentions?:string[]}).mentions??[])expect(cause.en,row.name).toContain(word);
  expect(cause.de.length,row.name).toBeGreaterThan(0);expect(cause.de,row.name).not.toBe(cause.en);
 }
});

test("the causes equal the independent Python oracle",()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./cause.py",import.meta.url)),fileURLToPath(new URL("./cause.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 const found=JSON.parse(done.stdout) as {kind:string;signal:string|null;test:string|null}[];
 expect(found.length).toBe(rows.length);
 for(const [at,row] of rows.entries()){const cause=remoteCauseV1(row.input as never);expect({kind:cause.kind,signal:cause.signal,test:cause.test?.name??null},row.name).toEqual(found[at]! as {kind:typeof cause.kind;signal:typeof cause.signal;test:string|null});}
});

test("every text of the causes exists in both languages with the same placeholders",()=>{
 const keys=Object.keys(schema.messages.en).filter(key=>key.startsWith("cause.")||key==="fault.failed");
 expect(keys.length).toBeGreaterThanOrEqual(9);
 for(const key of keys){
  const placeholders=(language:"en"|"de")=>[...((schema.messages[language] as Record<string,string>)[key]??"").matchAll(/\{(\w+)\}/gu)].map(item=>item[1]).sort();
  expect(placeholders("de"),key).toEqual(placeholders("en"));
 }
});

test("a real failing assertion, a real file that does not load and a real syntax error end in their own cause",async()=>{
 mkdirSync(scratch,{recursive:true});
 writeFileSync(join(scratch,"a.test.ts"),'import {expect,test} from "bun:test";\ntest("adds",()=>{expect(1+1).toBe(2);});\ntest("fails on purpose",()=>{expect(1+1).toBe(3);});\n');
 writeFileSync(join(scratch,"b.test.ts"),'import {test} from "bun:test";\nimport "./missing.ts";\ntest("never",()=>{});\n');
 writeFileSync(join(scratch,"c.test.ts"),'import {test} from "bun:test";\ntest("syntax",()=>{ const = ;});\n');
 const ran=async(file:string)=>{const done=await collect([process.execPath,"test",`./${file}`]);return{done,cause:remoteCauseV1({exitCode:done.exitCode,signal:done.signal,stdout:done.stdout,stderr:done.stderr})};};
 const failing=await ran("a.test.ts");
 expect(failing.done.exitCode).toBe(1);
 expect(failing.cause).toMatchObject({kind:"failing-test",test:{name:"fails on purpose"}});
 expect(failing.cause.en).toContain("Expected: 3");
 const missing=await ran("b.test.ts");
 expect(missing.cause.kind).toBe("no-test-ran");expect(missing.cause.en).toContain("Cannot find module './missing.ts'");
 const syntax=await ran("c.test.ts");
 expect(syntax.cause.kind).toBe("no-test-ran");expect(syntax.cause.en).toContain("Expected identifier");
});

test("a real child killed by a signal reports the signal and the status the host gives it",async()=>{
 const done=await collect([process.execPath,"-e","process.kill(process.pid,'SIGKILL')"]);
 expect(done.signal).toBe("SIGKILL");expect(done.exitCode).toBe(137);
 expect(remoteSignalOfV1(137)).toBe("SIGKILL");
 const cause=remoteCauseV1({exitCode:done.exitCode,signal:done.signal,stdout:done.stdout,stderr:done.stderr});
 expect(cause).toMatchObject({kind:"signal",signal:"SIGKILL",exitCode:137});
 expect(cause.en).toContain("SIGKILL");expect(cause.de).toContain("SIGKILL");
 expect(remoteExitCodeOfV1(null,"SIGBUS")).toBeGreaterThan(128);
 expect(remoteExitCodeOfV1(null,"SIGBUS")).not.toBe(128);
 expect(remoteExitCodeOfV1(null,null)).toBe(1);expect(remoteExitCodeOfV1(3,null)).toBe(3);
});

test("more output than the limit loses the middle, never the end where the cause is",async()=>{
 const program='const line="x".repeat(99)+"\\n";for(let at=0;at<20000;at++)process.stderr.write("line "+at+" "+line);process.stderr.write("error: expect(received).toBe(expected)\\n\\nExpected: 1\\nReceived: 2\\n\\n(fail) the very last test [0.1ms]\\n");process.exitCode=1;';
 const done=await collect([process.execPath,"-e",program],65536);
 expect(done.err.seen).toBeGreaterThan(2_000_000);
 expect(done.err.dropped).toBeGreaterThan(1_900_000);
 expect(Buffer.byteLength(done.stderr)).toBeLessThan(65536+200);
 expect(done.stderr.startsWith("line 0 ")).toBe(true);
 expect(done.stderr).toContain("bytes of the output were dropped here / ");
 expect(done.stderr).toContain("Bytes der Ausgabe wurden hier ausgelassen");
 const cause=remoteCauseV1({exitCode:done.exitCode,signal:done.signal,stdout:done.stdout,stderr:done.stderr});
 expect(cause).toMatchObject({kind:"failing-test",test:{name:"the very last test"}});
 const whole=new RemoteBoundedCaptureV1(1000);whole.push(Buffer.from("short"));
 expect(whole.bytes(remoteDroppedMarkerV1).toString()).toBe("short");expect(whole.dropped).toBe(0);
});

test("the worker answers a failed run with its cause, its capture and the end of its output in the fault, and the answer is valid",async()=>{
 const stderr="error: expect(received).toBe(expected)\n\nExpected: 3\nReceived: 2\n\n(fail) fails on purpose [0.6ms]\n\n 1 pass\n 1 fail\nRun 2026-x ended with exit code 1: log";
 const capture={stdoutBytes:0,stderrBytes:stderr.length,droppedStdoutBytes:0,droppedStderrBytes:0};
 const answer=await finished({exitCode:1,stdout:encode(""),stderr:encode(stderr),signal:null,capture});
 expect(remoteOperationProblemV1("Result",answer)).toBeUndefined();
 expect(answer).toMatchObject({status:"failed",exitCode:1,cause:{kind:"failing-test",test:{name:"fails on purpose"}},capture,fault:{code:"failed"}});
 expect(answer.fault.en).toContain("fails on purpose");expect(answer.fault.en).toContain("End of the output:");
 expect(answer.fault.de).toContain("Ende der Ausgabe:");expect(answer.fault.de).toContain("der erste fehlgeschlagene Test");
 const killed=await finished({exitCode:137,stdout:encode(""),stderr:encode("started\n"),signal:"SIGKILL"});
 expect(remoteOperationProblemV1("Result",killed)).toBeUndefined();
 expect(killed.cause).toMatchObject({kind:"signal",signal:"SIGKILL"});expect(killed.fault.en).toContain("SIGKILL");expect(killed.fault.de).toContain("SIGKILL");
 const mute=await finished({exitCode:1,stdout:encode(""),stderr:encode("")});
 expect(mute.cause.kind).toBe("exit");expect(mute.fault.en).toContain("printed nothing");
 const onlyStdout=await finished({exitCode:1,stdout:encode("error: Cannot find module './nope.ts'\n"),stderr:encode("")});
 expect(onlyStdout.cause.kind).toBe("no-test-ran");expect(onlyStdout.fault.en).toContain("Cannot find module './nope.ts'");
 expect(onlyStdout.fault.en).toContain("End of the output: error: Cannot find module");
 const passed=await finished({exitCode:0,stdout:encode("{}"),stderr:encode("")});
 expect(passed.status).toBe("done");expect(passed.cause).toBeUndefined();
 expect(remoteOperationTextV1("de","cause.dropped",{bytes:5})).toContain("5");
});

test("scratch folder is removed",()=>{rmSync(scratch,{recursive:true,force:true});expect(true).toBe(true);});
