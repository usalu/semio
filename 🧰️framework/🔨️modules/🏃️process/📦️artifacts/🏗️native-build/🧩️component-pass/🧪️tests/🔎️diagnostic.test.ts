import {test,expect} from "bun:test";
import {mkdtempSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {createInterface} from "node:readline";
import {Readable} from "node:stream";
import fixture from "./🔎️diagnostic.json" with {type:"json"};
import {createCompilerErrorsV1,nativeBuildPassEvidenceV1} from "../📣️diagnostic.ts";
import {BoundedDiagnosticsV1,cargoArtifactTempfailEvidenceV1} from "../../🟦️.ts";
import {renderBuildReportV1,type BuildReportInputV1} from "../../📈️telemetry/🟦️.ts";
import {artifacts,stubCargo} from "./🎭️stub/🟦️.ts";

const environment={SEMIO_LANGUAGE:"en"},limits={unitLines:200,totalLines:2000,lineChars:400};
const oracle=()=>{
 const python=Bun.which("python3")??Bun.which("python");expect(python).toBeTruthy();
 const run=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🔎️diagnostic.oracle.py")],{stdin:Buffer.from(JSON.stringify(fixture))});
 expect(run.stderr.toString()).toBe("");expect(run.exitCode).toBe(0);
 return JSON.parse(run.stdout.toString()) as {cases:{printed:string[];lines:string[];omitted:number;count:number}[];exits:boolean[]};
};

for(const[index,row]of fixture.cases.entries())test("compiler errors as the oracle says: "+row.name,()=>{
 const expected=oracle().cases[index]!,printed:string[]=[],errors=createCompilerErrorsV1({limits:fixture.limits,write:line=>printed.push(line),environment});
 for(const entry of row.passes){const scope=errors.pass(entry.pass);for(const attempt of entry.attempts){const observe=scope.attempt();for(const message of attempt)observe(message);}}
 expect(printed).toEqual(expected.printed);
 const hidden=expected.omitted?["[cargo] "+expected.omitted+" diagnostic line(s) not shown"]:[];
 expect(errors.report()).toEqual(expected.count?[...expected.lines,...hidden]:[]);
 expect(errors.failure(2000)).toEqual(expected.count?["[native-build] "+expected.count+" compiler error(s):",...expected.lines,...hidden]:[]);
});

test("the thrown failure is bounded and names what it leaves out in both languages",()=>{
 const errors=createCompilerErrorsV1({limits,write:()=>{},environment:{}}),observe=errors.pass("prototype").attempt();
 for(const message of fixture.cases[0]!.passes[0]!.attempts[0]!)observe(message);
 const lines=errors.failure(2);
 expect(lines.slice(0,2)).toEqual(["[native-build] 1 compiler error(s):","[native-build] 1 Compilerfehler:"]);
 expect(lines).toHaveLength(6);expect(lines.slice(-2)).toEqual(["[cargo] 3 diagnostic line(s) not shown","[cargo] 3 Diagnosezeile(n) nicht angezeigt"]);
});

for(const[index,row]of fixture.exits.entries())test("a failed Cargo pass reads as what it is: "+row.name,()=>{
 expect(oracle().exits[index]).toBe(row.admission);
 const scan=new BoundedDiagnosticsV1(null,()=>{},0,0),errors=createCompilerErrorsV1({limits,write:()=>{},environment}),observe=errors.pass("prototype").attempt();
 for(const message of row.messages){observe(message);for(const line of message.message.rendered.trimEnd().split("\n"))scan.line(line);}
 for(const line of row.stderr)scan.line(line);
 const tempfail=cargoArtifactTempfailEvidenceV1(scan,row.status,false,false)!==undefined;
 expect(tempfail).toBe(row.admission);
 const evidence=nativeBuildPassEvidenceV1({tempfail,status:row.status,errorLines:row.stderr,stderrTail:row.stderr,environment});
 const shown=[...evidence.errorLines,...evidence.stderrTail].join("\n");
 expect(shown.includes("could not compile")).toBe(!row.admission);
 expect(shown.includes("not a compile error")).toBe(row.admission);
 expect(shown.includes("[admission-tempfail]")).toBe(row.stderr.some(line=>line.includes("[admission-tempfail]")));
});

test("the report keeps compiler errors as a preformatted block with their source gutter",()=>{
 const block=["77 |     resolve(instance)","   |             ^^^^^^^^"];
 const input:BuildReportInputV1={title:"t",startedMs:0,endedMs:1,timeline:[],units:[],runs:[],stages:[],passes:[],critical:{segments:[],remainingMs:new Map(),coverage:0} as never,sections:[{title:"Compiler errors",text:block}]};
 expect(renderBuildReportV1(input)).toContain(["## Compiler errors","","~~~~text",...block,"~~~~"].join("\n"));
});

test("a rendered compiler error reaches the console before fake Cargo finishes",async()=>{
 const captured:unknown[]=[],root=mkdtempSync(join(artifacts,"diagnostic-")),cargo=stubCargo(root),shown:string[]=[],observe=createCompilerErrorsV1({limits,write:line=>shown.push(line),environment}).pass("prototype").attempt();
 const child=Bun.spawn([cargo.command,...cargo.args,"build","--manifest-path",join(root,"Cargo.toml"),"--profile","prototype","-p","example"],{env:{...process.env,STUB_MODE:"diagnostic-live",STUB_DIAGNOSTIC_FIXTURE:JSON.stringify(fixture.live)},stdout:"pipe",stderr:"pipe"});
 for await(const line of createInterface({input:Readable.fromWeb(child.stdout as any),crlfDelay:Infinity})){const value=JSON.parse(line);captured.push(value);observe(value);if(value.reason==="fixture-progress")expect(shown).toContain("[prototype] example@1 example: error: broken source");}
 expect(captured.slice(0,fixture.live.length)).toEqual(fixture.live);expect(await child.exited).toBe(101);
});

test("malformed diagnostic fields and terminal controls stay harmless",()=>{
 const shown:string[]=[],observe=createCompilerErrorsV1({limits,write:line=>shown.push(line),environment}).pass("pass").attempt();
 for(const value of[undefined,null,1,"x",{},fixture.live.at(-1),{reason:"compiler-message",message:{level:"error",rendered:"error: \u001b[31mred\u0007"}}])expect(()=>observe(value)).not.toThrow();
 expect(shown.join("\n")).toContain("red");expect(shown.join("")).not.toMatch(/[\x00-\x08\x0b-\x1f\x7f-\x9f]/u);
});
