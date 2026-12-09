/** 🩺️ Contract: the diagnostic ranks writers like an independent Python model, only reads (no collector runs), stops at its deadline naming what it did not measure, answers with the volume of a saturated host, and refuses unknown options in both languages.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {DISK_WRITERS_V1,type DiskWriterV1} from "../../🟦️.ts";
import {diskDiagnosticArgumentsV1,diskDiagnosticV1,formatDiskDiagnosticV1,runDiskDiagnosticV1} from "../🟦️.ts";

const cases=JSON.parse(readFileSync(join(import.meta.dir,"🧫️cases.json"),"utf8")) as {cases:{rows:{id:string;bytes:number}[];count:number;named:string[]}[]};
const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️cases.json")],{encoding:"utf8"});
const model=JSON.parse(run.stdout) as string[][];
const template=DISK_WRITERS_V1[0]!;
const writer=(id:string,measure:(signal?:AbortSignal)=>Promise<number>|number,collect?:()=>Promise<number>):DiskWriterV1=>({row:{...template,id,command:"repo free "+id},root:"/r/"+id,measure,...collect===undefined?{}:{collect}});
const facts=()=>({partition:"/",totalBytes:100*1024**3,freeBytes:16*1024});

test("the independent model ran",()=>{expect(run.status).toBe(0);expect(model.length).toBe(cases.cases.length);});

test("the ranking, the cut after the count and the named consumers equal the independent model",async()=>{
 for(const [index,row] of cases.cases.entries()){
  let collected=0;
  const report=await diskDiagnosticV1({path:"/",facts,count:row.count,writers:row.rows.map(item=>writer(item.id,()=>item.bytes,async()=>{collected++;return 1;}))});
  expect(report.consumers.map(item=>item.id),JSON.stringify(row)).toEqual(model[index]!);
  expect(collected,"a diagnostic never collects").toBe(0);expect(report.cut).toBe(false);expect(report.measured).toBe(row.rows.length);
 }
});

test("a host with 16 KiB free is answered, and a writer that never answers is cut after its own time slice and named while the others are still measured",async()=>{
 const slow=writer("slow",signal=>new Promise<number>((_,fail)=>signal?.addEventListener("abort",()=>fail(Error("cut")))));
 const started=Date.now();
 const report=await diskDiagnosticV1({path:"/",facts,deadlineMilliseconds:5000,writerMilliseconds:100,writers:[writer("fast",()=>5000),slow,writer("after",()=>9000)]});
 expect(Date.now()-started).toBeLessThan(3000);
 expect(report.volume).toMatchObject({freeBytes:16*1024,partition:"/"});expect(report.volume!.usedPercent).toBeGreaterThan(99.9);
 expect(report.consumers.map(item=>item.id)).toEqual(["after","fast"]);expect(report.skipped).toEqual(["slow"]);expect(report.cut).toBe(true);expect(report.measured).toBe(2);
 const lines=formatDiskDiagnosticV1(report,"both","/");
 expect(lines.some(line=>line.includes("not measured in time: slow"))).toBe(true);expect(lines.some(line=>line.includes("nicht rechtzeitig gemessen: slow"))).toBe(true);
 expect(lines.filter(line=>line.includes("Read only")||line.includes("Nur gelesen")).length).toBe(2);
});

test("the command prints the lines or the JSON and refuses unknown options and deadlines in both languages",async()=>{
 const lines:string[]=[],context={workspace:"/",environment:{},language:"de" as const,write:(line:string)=>lines.push(line),writers:[writer("a",()=>1234567)]};
 expect(await runDiskDiagnosticV1([],context,{signal:new AbortController().signal})).toBe(0);expect(lines.join("\n")).toContain("freigeben mit: repo free a");
 lines.length=0;await runDiskDiagnosticV1(["--json"],context,{signal:new AbortController().signal});expect(JSON.parse(lines.join("\n")).consumers[0].id).toBe("a");
 expect(()=>diskDiagnosticArgumentsV1(["--bogus"])).toThrow(/Unknown option --bogus[\s\S]*Unbekannte Option --bogus/u);
 expect(()=>diskDiagnosticArgumentsV1(["--deadline=0"])).toThrow(/whole number[\s\S]*ganze Zahl/u);expect(()=>diskDiagnosticArgumentsV1(["--deadline=301"])).toThrow();
 expect(diskDiagnosticArgumentsV1(["--deadline=45","--inodes","--lang=en"])).toEqual({json:false,inodes:true,deadlineMilliseconds:45000});
});
