/** 🧵️ Contract: the output of a run lands in its output log from inside the process that owns the run, nothing else copies into it, and the log stops at its bound.
 * @see ../🟦️.ts */
import{afterEach,expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{RUN_RECORD_POLICY_V1,finishRunDirectoryV1,readRunRecordV1,startRunV1}from"../../🟦️.ts";
import{teeRunOutputV1,copyOwnedRunOutputV1,type RunTeeStreamV1}from"../🟦️.ts";
import{Database}from"bun:sqlite";
import fixture from"./copy.json";
import capture from "../../🧪️tests/🧫️fixtures/capture.json";

const roots:string[]=[];
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});
const stream=(log:unknown[])=>({write(chunk:string|Uint8Array,...rest:unknown[]):boolean{log.push(typeof chunk==="string"?chunk:Buffer.from(chunk).toString());return rest.length===0;}}) satisfies RunTeeStreamV1;
const opened=(pid:number)=>{const root=mkdtempSync(join(tmpdir(),"run-tee-"));roots.push(root);const run=startRunV1(root,{command:"repo run a:b",pid,now:()=>1000,random:()=>"tee000"});return{run,environment:{[RUN_RECORD_POLICY_V1.environmentDirectory]:run.directory}};};

test("everything written to both streams is copied into the output log in order, strings in their encoding and bytes as they are, and the streams still receive it",()=>{
 const{run,environment}=opened(4242),out:unknown[]=[],err:unknown[]=[],streams={stdout:stream(out),stderr:stream(err)};
 expect(teeRunOutputV1(environment,streams,{pid:4242})).toBe(true);
 expect(streams.stdout.write("one\n")).toBe(true);streams.stderr.write("two\n");streams.stdout.write(new TextEncoder().encode("drei \u00e4\n"));streams.stdout.write("vier\n","utf8");
 expect(readFileSync(run.outputPath,"utf8")).toBe("one\ntwo\ndrei \u00e4\nvier\n");
 expect(out).toEqual(["one\n","drei \u00e4\n","vier\n"]);expect(err).toEqual(["two\n"]);
});

test("the owning writer settles coverage even when its output is empty", () => {
 const { run, environment } = opened(4242), streams = { stdout: stream([]), stderr: stream([]) };
 expect(teeRunOutputV1(environment, streams, { pid: 4242 })).toBe(true);
 finishRunDirectoryV1(run.directory, { exitCode: 0 });
 expect(readRunRecordV1(run.directory)?.capture).toEqual(capture.cases.find((row) => row.stdout.route === "process-writer")?.expected);
 expect(readFileSync(run.outputPath, "utf8")).toBe("");
});

test("only the process the run was opened for tees: another pid, a finished run, no variable and a missing record copy nothing",()=>{
 const{run,environment}=opened(4242),streams={stdout:stream([]),stderr:stream([])},original=streams.stdout.write;
 expect(teeRunOutputV1(environment,streams,{pid:9999})).toBe(false);expect(streams.stdout.write).toBe(original);
 finishRunDirectoryV1(run.directory,{exitCode:0});expect(readRunRecordV1(run.directory)?.capture).toBeUndefined();expect(teeRunOutputV1(environment,streams,{pid:4242})).toBe(false);
 expect(teeRunOutputV1({},streams,{pid:4242})).toBe(false);expect(teeRunOutputV1({[RUN_RECORD_POLICY_V1.environmentDirectory]:join(run.directory,"missing")},streams,{pid:4242})).toBe(false);
 streams.stdout.write("x");expect(readFileSync(run.outputPath,"utf8")).toBe("");
});

test("the log stops at its bound with one bilingual marker line while the streams keep working",()=>{
 const{run,environment}=opened(4242),out:unknown[]=[],streams={stdout:stream(out),stderr:stream([])};
 expect(teeRunOutputV1(environment,streams,{pid:4242,maximumBytes:10})).toBe(true);
 streams.stdout.write("12345");streams.stdout.write("678901");streams.stdout.write("x");
 const text=readFileSync(run.outputPath,"utf8");
 expect(text.startsWith("12345"+RUN_RECORD_POLICY_V1.truncatedLine)).toBe(true);expect(text).toContain("Ausgabeprotokoll voll");expect(text.endsWith("x")).toBe(false);expect(out).toEqual(["12345","678901","x"]);
});

 test("direct owned output shares the run log limit without writing the stream",()=>{
 const{run,environment}=opened(4242),out:unknown[]=[],streams={stdout:stream(out),stderr:stream([])},unowned=stream([]),db=new Database(":memory:");
 try{const oracle=db.query("SELECT ?1 || ?2 AS text, length(?1 || ?2) AS bytes").get(fixture.first,fixture.direct) as {text:string;bytes:number};expect(oracle.text).toBe(fixture.expected);expect(oracle.bytes).toBe(fixture.limit);copyOwnedRunOutputV1(unowned,"unowned");expect(teeRunOutputV1(environment,streams,{pid:4242,maximumBytes:fixture.limit})).toBe(true);streams.stdout.write(fixture.first);copyOwnedRunOutputV1(streams.stdout,fixture.direct);expect(readFileSync(run.outputPath,"utf8")).toBe(oracle.text);expect(out).toEqual([fixture.first]);copyOwnedRunOutputV1(streams.stdout,fixture.overflow);copyOwnedRunOutputV1(streams.stdout,fixture.overflow);expect(readFileSync(run.outputPath,"utf8")).toBe(oracle.text+RUN_RECORD_POLICY_V1.truncatedLine);}finally{db.close();}
});
