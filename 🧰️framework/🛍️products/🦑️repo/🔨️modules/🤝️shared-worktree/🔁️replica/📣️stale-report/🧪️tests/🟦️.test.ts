/** 📣️ Contract: every held stale write the engine logs becomes one fleet blocker per path through the blockers domain; the parsed log, the fold per path, the summary, the detail and the fingerprint equal an independent Python model (`json`, `re`, `hashlib`), the same path on several origins is one blocker with confirmations, a repeated record adds nothing, a new digest pair is a confirmation, and a failing submission is swallowed and said.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {Blockers,fingerprint} from "../../../../🚧️blockers/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {createRealStaleWriteReporterV1,createStaleWriteReporterV1,foldStaleWritesV1,parseStaleWritesV1,readStaleWriteLogV1,staleWriteRequestV1} from "../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const python=process.env.SEMIO_PYTHON??"python3";
const model=()=>{const run=spawnSync(python,["-I",here("../🐍️.py"),here("../🧬️schema/🔣️.json"),here("../🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as {reports:{path:string;count:number;summary:string;detail:string;fingerprint:string}[]};};
const folder=()=>{const root=mkdtempSync(join(tmpdir(),"stale-report-"));scratch.push(root);return root;};
const policy=schema.definitions.ReportPolicy.const;

test("the log parses, folds per path and reports the summary, detail and fingerprint of the independent Python model",()=>{
 const expected=model(),rows=parseStaleWritesV1(vectors.log),folded=[...foldStaleWritesV1(rows)];
 expect(rows.length).toBe(5);
 expect(folded.map(([path,held])=>[path,held.length])).toEqual(expected.reports.map(row=>[row.path,row.count]));
 folded.forEach(([path,held],index)=>{
  const request=staleWriteRequestV1(path,held),want=expected.reports[index]!;
  expect(request.summary).toBe(want.summary);
  expect(request.detail).toBe(want.detail);
  expect(fingerprint(request.category!,request.area,request.summary)).toBe(want.fingerprint);
  expect(request.agent).toBe("fleet-replica-stale");
  expect(request.severity).toBe("degrading");
  expect(request.suggestion?.scope).toBe("fleet");
 });
 const first=staleWriteRequestV1("src/alpha.ts",rows.filter(row=>row.path==="src/alpha.ts"));
 expect(first.detail).toContain("g1-server");
 expect(first.detail).toContain("g1-m12");
 expect(first.detail).toContain("a".repeat(64));
 expect(first.detail).toContain("b".repeat(64));
});

test("the summary names the path only, so every origin and digest of one path is one blocker with confirmations and a new digest pair confirms again",()=>{
 const root=folder(),rows=parseStaleWritesV1(vectors.log);
 const make=(origin:string,read:()=>typeof rows)=>createStaleWriteReporterV1({read,say:()=>{},schedule:run=>run(),submit:request=>{new Blockers(root,origin).report({...request,evidence:[...request.evidence]});}});
 const one=make("g1-m01",()=>rows),two=make("g1-m02",()=>rows.filter(row=>row.path==="src/alpha.ts"));
 one();one();two();
 const list=new Blockers(root,"g1-m01").list({},Date.now()).blockers;
 expect(list.length).toBe(3);
 const row=list.find(each=>each.summary.endsWith("src/alpha.ts"))!;
 expect(row.origins?.length??row.occurrences).toBeGreaterThanOrEqual(2);
 const extra=[...rows,{version:1 as const,path:"src/alpha.ts",loser:{origin:"g1-m09",sha256:"d".repeat(64)},head:{origin:"g1-m12",sha256:"b".repeat(64)},atMs:1797430900000}];
 const again=make("g1-m01",()=>extra);
 again();
 expect(new Blockers(root,"g1-m01").list({},Date.now()).blockers.length).toBe(3);
});

test("a repeated log reports each path once per reporter and a failing submission is swallowed and said in both languages",async()=>{
 const rows=parseStaleWritesV1(vectors.log),said:string[]=[],sent:string[]=[];
 const good=createStaleWriteReporterV1({read:()=>rows,say:line=>said.push(line),schedule:run=>run(),submit:request=>{sent.push(request.summary);}});
 good();good();
 expect(sent.length).toBe(3);
 const bad=createStaleWriteReporterV1({read:()=>rows,say:line=>said.push(line),schedule:run=>run(),submit:()=>{throw new Error("store down");}});
 expect(()=>bad()).not.toThrow();
 const late=createStaleWriteReporterV1({read:()=>rows,say:line=>said.push(line),schedule:run=>run(),submit:()=>Promise.reject(new Error("late"))});
 late();
 await new Promise(done=>setTimeout(done,10));
 expect(said.some(line=>line.includes("store down")&&line.includes(" / "))).toBe(true);
 expect(said.some(line=>line.includes("late"))).toBe(true);
 const broken=createStaleWriteReporterV1({read:()=>{throw new Error("unreadable");},say:line=>said.push(line),schedule:run=>run(),submit:()=>undefined});
 expect(()=>broken()).not.toThrow();
});

test("the real reporter reads the engine log of the worktree and files the blockers after the turn; a missing log reports nothing",async()=>{
 const root=folder();
 const real=createRealStaleWriteReporterV1({root,origin:"g1-m05",say:()=>{}});
 real();
 await new Promise(done=>setTimeout(done,10));
 expect(new Blockers(root,"g1-m05").list({},Date.now()).blockers.length).toBe(0);
 mkdirSync(join(root,...policy.lostPath.split("/")),{recursive:true});
 appendFileSync(join(root,...policy.logPath.split("/")),vectors.log);
 expect(readStaleWriteLogV1(root).length).toBe(vectors.log.length);
 real();
 await new Promise(done=>setTimeout(done,20));
 expect(new Blockers(root,"g1-m05").list({},Date.now()).blockers.length).toBe(3);
});

test("the boot stage loads the reporter beside the activity watchdog and polls it on the same cadence, and both engines log the record the reporter reads",()=>{
 const supervisor=readFileSync(here("../../🛟️supervisor/🟦️.ts"),"utf8"),typescript=readFileSync(here("../../🟦️.ts"),"utf8"),rust=readFileSync(here("../../⚙️engine/🦀️.rs"),"utf8");
 expect(supervisor).toContain('"📣️stale-report","🟦️.ts"');
 expect(supervisor).toContain("staleReport?.()");
 expect(typescript).toContain('".cache","f","lost","stale-writes.jsonl"');
 expect(rust).toContain(`const STALE_WRITES_FILE: &str = "${policy.logPath}";`);
});
