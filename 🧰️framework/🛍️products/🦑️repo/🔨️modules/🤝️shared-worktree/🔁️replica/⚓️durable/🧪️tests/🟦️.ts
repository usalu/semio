import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {createDurabilityV1,createTornLedgerV1,DURABLE_POLICY_V1,tornFindingV1,tornVerdictV1,zeroFileV1,type TornRecordedV1} from "../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=():string=>{const path=mkdtempSync(join(tmpdir(),"durable-"));scratch.push(path);return path;};
type Content=Readonly<{zero?:number;text?:string}>;
const bytesOf=(content:Content):Buffer=>Buffer.concat([Buffer.alloc(content.zero??0),Buffer.from(content.text??"","utf8")]);
const sha=(bytes:Buffer):string=>createHash("sha256").update(bytes).digest("hex");
const python=Bun.which("python3")??Bun.which("python");

test("the fixture is closed against the schema",()=>{
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Fixture"},schema).validate(fixture)).toEqual([]);
});

async function decide():Promise<Record<string,string>>{
 const directory=temp(),verdicts:Record<string,string>={};
 for(const [index,row] of fixture.cases.entries()){
  const observed=bytesOf(row.observed),file=join(directory,String(index));
  writeFileSync(file,observed);
  const before=row.recorded?.operation==="put"?bytesOf((row.recorded as {content?:Content}).content??{}):undefined;
  const recorded:TornRecordedV1|undefined=row.recorded===null?undefined:{operation:row.recorded.operation as TornRecordedV1["operation"],...before===undefined?{}:{bytes:before.length,sha256:sha(before)}};
  verdicts[row.name]=tornVerdictV1(recorded,{bytes:observed.length,sha256:sha(observed),zero:await zeroFileV1(file)});
 }
 return verdicts;
}

test("every case of the shared fixture gets its verdict from the bytes on disk",async()=>{
 const verdicts=await decide();
 for(const row of fixture.cases)expect(verdicts[row.name],row.name).toBe(row.verdict);
});

test("the findings are the bilingual sentences of the fixture",()=>{
 for(const row of fixture.findings)expect(tornFindingV1(row.origin,row.torn),row.name).toEqual(row.finding as never);
});

test.skipIf(python===null)("the Python oracle decides every case and renders every finding alike",async()=>{
 const run=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"..","📖️texts","🔣️.json")],{stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 const oracle=JSON.parse(run.stdout.toString()) as {verdicts:Record<string,string>;findings:Record<string,unknown>};
 expect(oracle.verdicts).toEqual(await decide());
 for(const row of fixture.findings)expect(oracle.findings[row.name],row.name).toEqual(tornFindingV1(row.origin,row.torn) as never);
});

test("an empty file and a file with a NUL-free first chunk are not all-NUL",async()=>{
 const directory=temp();
 writeFileSync(join(directory,"empty"),"");
 writeFileSync(join(directory,"late"),Buffer.concat([Buffer.alloc(1<<20),Buffer.from("x")]));
 expect(await zeroFileV1(join(directory,"empty"))).toBe(false);
 expect(await zeroFileV1(join(directory,"late"))).toBe(false);
});

test("the ledger reports restores until the finding window after the last one, then starts afresh",()=>{
 const ledger=createTornLedgerV1(),window=DURABLE_POLICY_V1.findingMilliseconds;
 expect(ledger.current(0)).toBeUndefined();
 for(let index=0;index<7;index++)ledger.note(`p/${index}`,1000+index);
 ledger.note("p/0",1010);
 expect(ledger.current(2000)).toEqual({count:8,sinceMs:1000,sample:["p/0","p/1","p/2","p/3","p/4"]});
 expect(ledger.current(1010+window-1)?.count).toBe(8);
 expect(ledger.current(1010+window)).toBeUndefined();
 ledger.note("q",1010+window);
 expect(ledger.current(1010+window)).toEqual({count:1,sinceMs:1010+window,sample:["q"]});
});

test("the barrier flushes noted directories on POSIX, walks up from a vanished one and replaces the sentinel on Windows",async()=>{
 const state=temp(),tree=temp();
 mkdirSync(join(tree,"a","b"),{recursive:true});
 const posix=createDurabilityV1(state,"linux");
 posix.note(join(tree,"a","b"));posix.note(join(tree,"gone","deeper"));
 expect(posix.pending()).toBe(2);
 await posix.settle();
 expect(posix.pending()).toBe(0);
 expect(existsSync(join(state,DURABLE_POLICY_V1.sentinel))).toBe(false);
 const windows=createDurabilityV1(state,"win32");
 await windows.settle();
 expect(existsSync(join(state,DURABLE_POLICY_V1.sentinel))).toBe(false);
 windows.note(join(tree,"a"));
 await windows.settle();
 windows.note(join(tree,"a"));
 await windows.settle();
 expect(readFileSync(join(state,DURABLE_POLICY_V1.sentinel),"utf8")).toBe("2");
 expect(existsSync(join(state,`${DURABLE_POLICY_V1.sentinel}.next`))).toBe(false);
 expect(windows.pending()).toBe(0);
});

test("a cancelled barrier keeps every noted directory pending",async()=>{
 const barrier=createDurabilityV1(temp(),"linux"),controller=new AbortController();
 barrier.note(temp());controller.abort();
 await expect(barrier.settle(controller.signal)).rejects.toThrow();
 expect(barrier.pending()).toBe(1);
});
