/** 🕳️ Contract: the scan names every target of the shared tree that is not there and nothing else, its Python twin finds the same, the journals name who has a file, the report reaches `repo fleet status` in English and German, and only a hub with room takes a turn. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync,existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,posix} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import cases from "../🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import {missingTargetHoldersV1,missingTargetsScanV1,readMissingTargetsFactV1,validateMissingTargetsReportV1,writeMissingTargetsReportV1,type MissingTargetsReportV1} from "../🟦️.ts";
import {missingTargetsHubV1,missingTargetsLoopV1,missingTargetsRunV1,missingTargetsTurnV1,type MissingTargetsTurnRequestV1} from "../⏲️turn/🟦️.ts";
import {summarizeFleetV1} from "../../../🚢️fleet-status/🟦️.ts";

const temporary:string[]=[];
afterAll(()=>{for(const one of temporary)rmSync(one,{recursive:true,force:true});});
const folder=()=>{const made=mkdtempSync(join(tmpdir(),"missing-targets-"));temporary.push(made);return made;};
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const tree=()=>{const root=folder();for(const [path,text] of Object.entries(cases.tree))put(root,path,text);expect(spawnSync("git",["init","-q"],{cwd:root}).status).toBe(0);return root;};
const store=()=>{
 const root=folder();
 for(const row of cases.journal)put(root,`v1/origins/${row.origin}/segments/000000000001.jsonl`,row.events.map(event=>JSON.stringify(event)).join("\n")+"\n");
 return root;
};
const shape=(rows:readonly {kind:string;target:string;importers:readonly string[]}[])=>rows.map(row=>({kind:row.kind,target:row.target,importers:[...row.importers].sort()})).sort((a,b)=>(a.kind+a.target).localeCompare(b.kind+b.target));

test("the scan names exactly the missing targets of the shared cases",async()=>{
 const seen:[number,number][]=[],found=await missingTargetsScanV1(tree(),{progress:(done,total)=>seen.push([done,total])});
 expect(shape(found.findings)).toEqual(shape(cases.expected));
 expect(seen.at(-1)).toEqual([found.files,found.files]);
});

test("the Python twin finds the same targets",()=>{
 const oracle=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),tree()],{encoding:"utf8"});
 expect(oracle.stderr).toBe("");
 expect(shape(JSON.parse(oracle.stdout))).toEqual(shape(cases.expected));
});

test("Bun's own import scanner names the same missing modules",()=>{
 const root=tree(),transpiler=new Bun.Transpiler({loader:"tsx"});
 for(const importer of ["🧰️framework/app/🟦️.ts","🧰️framework/app/🧪️tests/🟦️.ts"]){
  const own=cases.expected.filter(row=>row.kind==="import"&&row.importers.includes(importer)).map(row=>row.target).sort();
  const theirs=transpiler.scanImports(readFileSync(join(root,importer),"utf8")).map(row=>row.path).filter(path=>path.startsWith("./")||path.startsWith("../")).map(path=>posix.join(posix.dirname(importer),path.split("?")[0]!)).filter(path=>!path.startsWith("..")&&!path.includes("🤖️generated")&&!path.includes("/pkg/")&&![path,path+".ts"].some(one=>existsSync(join(root,one))));
  expect([...new Set(theirs)].sort()).toEqual(own);
 }
});

test("a cancelled scan stops",async()=>{
 await expect(missingTargetsScanV1(tree(),{signal:AbortSignal.abort(Error("stop"))})).rejects.toThrow("stop");
});

const published=async(atMs:number)=>{
 const root=tree(),shared=store(),scanned=await missingTargetsScanV1(root),findings=await missingTargetHoldersV1(shared,scanned.findings,Date.now());
 const report:MissingTargetsReportV1={version:1,origin:"g1-server",atMs,milliseconds:1,files:scanned.files,total:findings.length,findings};
 writeMissingTargetsReportV1(shared,report);
 return {shared,report};
};

test("the journals say who put or deleted a missing file last, and the report matches its schema",async()=>{
 const {report}=await published(5);
 expect(Object.fromEntries(report.findings.flatMap(row=>row.holder===undefined?[]:[[row.target,row.holder]]))).toEqual(cases.holders as Record<string,NonNullable<MissingTargetsReportV1["findings"][number]["holder"]>>);
 expect(validateMissingTargetsReportV1(report)).toEqual([]);
 expect(new Ajv({strict:false}).validate({...schema,$ref:"#/definitions/Report"},report)).toBe(true);
 expect(validateMissingTargetsReportV1({...report,extra:1})).not.toEqual([]);
});

test("fleet status reports each target with importer, machine and holder in English and German",async()=>{
 const now=10_000_000,{shared}=await published(now-3_000),fact=readMissingTargetsFactV1(shared,now)!;
 expect([fact.origin,fact.ageSeconds,fact.total]).toEqual(["g1-server",3,cases.expected.length]);
 expect(fact.rows.slice(0,2).map(row=>row.holder).sort()).toEqual(["g1-m03","g1-m05"]);
 for(const [language,sent,deleted] of [["en","g1-m03 has it","g1-m05 deleted it last"],["de","g1-m03 hat es","g1-m05 hat es zuletzt gelöscht"]] as const){
  const findings=summarizeFleetV1({version:1,atMs:now,workspace:shared,sources:[],missingTargets:fact},language).findings;
  const text=(id:string)=>findings.find(row=>row.id===id)!.text;
  expect(text("missing-target-sent")).toContain(sent);
  expect(text("missing-target-sent")).toContain("🧰️framework/app/gone/🟦️");
  expect(text("missing-target-deleted")).toContain(deleted);
  expect(findings.filter(row=>row.id.startsWith("missing-target")).every(row=>row.severity==="warn"&&!/\{\w+\}/u.test(row.text))).toBe(true);
 }
 const old=summarizeFleetV1({version:1,atMs:now,workspace:shared,sources:[],missingTargets:{...fact,total:99,ageSeconds:policy.limits.staleHours*3600+1}},"en").findings.map(row=>row.id);
 expect(old).toContain("missing-targets-stale");expect(old).toContain("missing-targets-more");
});

const request=(shared:string,lines:string[]=[],signal=new AbortController().signal):MissingTargetsTurnRequestV1=>({root:shared,origin:"g1-server",store:shared,environment:process.env,write:line=>lines.push(line),signal});

test("a turn runs only on a hub with room and at most once per interval",async()=>{
 expect(missingTargetsHubV1("g1-server")).toBe(true);expect(missingTargetsHubV1("g1-m03")).toBe(false);
 const shared=folder(),lines:string[]=[];let runs=0;
 const run=async()=>{runs++;put(shared,"v1/origins/g1-server/missing-targets.json","{}");};
 expect(await missingTargetsTurnV1({...request(shared),origin:"g1-m03"},{run})).toBe("not-hub");
 expect(await missingTargetsTurnV1(request(shared,lines),{run,busy:async()=>true})).toBe("busy");
 expect(lines.length).toBe(2);
 expect(await missingTargetsTurnV1(request(shared),{run,busy:async()=>false})).toBe("ran");
 expect(await missingTargetsTurnV1(request(shared),{run,busy:async()=>false})).toBe("recent");
 const before=new Date(Date.now()-(policy.schedule.intervalMinutes+1)*60_000);
 utimesSync(join(shared,"v1/origins/g1-server/missing-targets.json"),before,before);
 expect(await missingTargetsTurnV1(request(shared),{run,busy:async()=>false})).toBe("ran");
 expect(runs).toBe(2);
 expect(await missingTargetsTurnV1(request(folder()),{busy:async()=>false,run:async()=>{throw Error("boom");}})).toBe("failed");
});

test("the loop takes turns until the round is over",async()=>{
 const over=new AbortController();let turns=0;
 await missingTargetsLoopV1(request(folder()),over.signal,{busy:async()=>false,run:async()=>{turns++;},sleep:async()=>{if(turns===2)over.abort();}});
 expect(turns).toBe(2);
});

test("the real scan runs in a process of its own, publishes its report and ends on cancellation",async()=>{
 const root=tree(),shared=store(),lines:string[]=[];
 await missingTargetsRunV1({...request(shared,lines),root});
 expect(readMissingTargetsFactV1(shared,Date.now())!.total).toBe(cases.expected.length);
 expect(lines.some(line=>line.startsWith("fehlende Ziele:"))).toBe(true);
 await expect(missingTargetsRunV1({...request(shared,[],AbortSignal.abort()),root})).rejects.toThrow();
},60_000);

test("the fleet status oracle words the same findings on seeded facts",()=>{
 const oracle=spawnSync("python3",[fileURLToPath(new URL("../../../🚢️fleet-status/🧪️tests/🐍️.py",import.meta.url)),"generate","101","150"],{encoding:"utf8",maxBuffer:1<<28});
 expect(oracle.stderr).toBe("");
 const own=(findings:readonly {id:string}[])=>findings.filter(row=>row.id.startsWith("missing-target"));
 const seen=new Set<string>();
 for(const line of oracle.stdout.split("\n").filter(Boolean)){
  const row=JSON.parse(line);
  expect(own(summarizeFleetV1(row.facts,row.language).findings),row.id).toEqual(own(row.report.findings));
  for(const finding of own(row.report.findings))seen.add(finding.id);
 }
 expect(seen.size).toBe(5);
},120_000);
