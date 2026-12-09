import {test,expect} from "bun:test";
import {mkdtempSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {createInterface} from "node:readline";
import {Readable} from "node:stream";
import fixture from "./🔎️diagnostic.json" with {type:"json"};
import {firstFatalCompilerDiagnosticV1} from "../📣️diagnostic.ts";
import {artifacts,stubCargo} from "./🎭️stub/🟦️.ts";

test("first compiler error reaches progress before fake Cargo finishes",async()=>{
 const python=Bun.which("python3")??Bun.which("python");expect(python).toBeTruthy();
 const oracle=Bun.spawnSync([python!,"-I","-c","import json,sys\na=json.loads(sys.stdin.read())\nprint(next((i for i,x in enumerate(a) if x.get('reason')=='compiler-message' and x.get('message',{}).get('level')=='error'),-1))"],{stdin:Buffer.from(JSON.stringify(fixture))});
 expect(oracle.exitCode).toBe(0);expect(Number(oracle.stdout.toString())).toBe(1);
 const captured:unknown[]=[];
 const root=mkdtempSync(join(artifacts,"diagnostic-")),cargo=stubCargo(root),shown:string[]=[],report=firstFatalCompilerDiagnosticV1("prototype",line=>shown.push(line));
 const child=Bun.spawn([cargo.command,...cargo.args,"build","--manifest-path",join(root,"Cargo.toml"),"--profile","prototype","-p","example"],{env:{...process.env,STUB_MODE:"diagnostic-live",STUB_DIAGNOSTIC_FIXTURE:JSON.stringify(fixture)},stdout:"pipe",stderr:"pipe"});
 for await(const line of createInterface({input:Readable.fromWeb(child.stdout as any),crlfDelay:Infinity})){const value=JSON.parse(line);captured.push(value);report(value);if(value.reason==="fixture-progress"){expect(shown).toHaveLength(1);expect(shown[0]).toContain("broken source");expect(shown[0]).toContain("E1234");expect(shown[0]).toContain("example.rs:7:3");}}
 expect(captured.slice(0,fixture.length)).toEqual(fixture);expect(await child.exited).toBe(101);expect(shown).toHaveLength(1);expect(shown[0]!.length).toBeLessThanOrEqual(1024);
});

test("malformed diagnostic fields and terminal controls stay harmless",()=>{
 const shown:string[]=[],report=firstFatalCompilerDiagnosticV1("pass\u001b[2J",line=>shown.push(line));
 expect(()=>report(fixture.at(-1))).not.toThrow();expect(shown).toHaveLength(1);expect(shown[0]).toContain("evil[31mfile.rs:7:3");expect(shown[0]).not.toMatch(/[\x00-\x1f\x7f-\x9f]/u);expect(shown[0]!.length).toBeLessThanOrEqual(1024);
});
