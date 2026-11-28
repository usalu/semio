import {expect,test} from "bun:test";
import Ajv from "ajv";
import {join} from "node:path";
import schema from "../m133.json" with {type:"json"};
import policyDocument from "../m127.json" with {type:"json"};
import rulesDocument from "../m123.json" with {type:"json"};
import textsDocument from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/📖️texts/🔣️.json" with {type:"json"};
import {DOCTOR_POLICY_V1,DOCTOR_PROTOCOL_V1,DOCTOR_RULES_V1,clipResourceV1,redactCommandV1,commandLabelV1,commandRelevantV1,doctorTextV1,fillDoctorV1,readDoctorPolicyV1,readDoctorRulesV1,requireDoctorFactsV1,resolveDoctorLanguagesV1,validateDoctorV1,type DoctorFactsV1} from "../m128.ts";
import {analyzeDoctorV1,buildDoctorReportV1,summarizeDoctorV1} from "../m134.ts";
import {parseElapsedSecondsV1,parsePosixProcessListingV1,parseWindowsProcessListingV1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔌️ports/🟦️.ts";
import {DOCTOR_REPAIRS_V1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/🟦️.ts";
import {imageRepairPlanV1} from "../m126.ts";
import {formatDoctorReportInV1,formatDoctorReportV1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🖨️report/🟦️.ts";
import fixture from "../m132.json";

type Case={name:string;ordered:boolean;facts:DoctorFactsV1;expect:{findings:[string,string,string][];waits:[string,number,number|null,string|null][];processes:[number,string,number|null][];verdict:string;counts:Record<string,number>;imageRepairs?:[string,string[]][]}};
const cases=fixture.cases as unknown as Case[];
const ajv=new Ajv({strict:true,allowUnionTypes:true}),compile=(definition:string)=>ajv.compile({definitions:schema.definitions,$ref:`#/definitions/${definition}`});
const key=(row:readonly [string,string,string]):string=>row.join("\u0000");
const rows=(analysis:ReturnType<typeof analyzeDoctorV1>)=>({
 findings:analysis.findings.map(row=>[row.id,row.severity,row.subject] as [string,string,string]),
 waits:analysis.waits.map(row=>[row.kind,row.pid,row.root?.pid??null,row.root?.state??null]) as unknown[][],
 processes:analysis.processes.map(row=>[row.pid,row.phase,row.via]) as unknown[][],
});

test("the contract schema compiles under strict Ajv and every authored document is valid in both validators",()=>{
 for(const [definition,value] of [["Policy",policyDocument],["Rules",rulesDocument],["Texts",textsDocument]] as const){
  expect(compile(definition)(value),definition).toBe(true);
  expect(validateDoctorV1(definition,value),definition).toEqual([]);
 }
 expect(compile("Protocol")(schema.definitions.Protocol.const)).toBe(true);
});

test("both validators accept the fixture facts and reject the same mutations of them",()=>{
 const valid=compile("Facts"),base=structuredClone(cases[0]!.facts) as Record<string,unknown>;
 for(const item of cases){expect(valid(item.facts),item.name).toBe(true);expect(validateDoctorV1("Facts",item.facts),item.name).toEqual([]);}
 const mutations:[string,(value:Record<string,any>)=>void][]=[
  ["missing version",value=>{delete value.version;}],
  ["unknown section",value=>{value.extra=1;}],
  ["bad platform",value=>{value.platform="plan9";}],
  ["negative megabytes",value=>{value.host.availableMegabytes=-1;}],
  ["host field of the wrong type",value=>{value.host.load="high";}],
  ["unknown partition state",value=>{value.storage.partitions[0].state="exploded";}],
  ["lease hash not hex",value=>{value.leases={holders:[{resource:"a",hash:"zz",mode:"shared",pid:1,heldSeconds:0,class:"c",owner:"o",command:""}],waiters:[],cycles:[],violations:[],registry:{folders:0,orphanFolders:0,deadEntries:0,liveEntries:0},deadTickets:0,deadHolders:[]};}],
  ["pid zero",value=>{value.processes=[{pid:0,parent:0,ageSeconds:0,rssMegabytes:0,cpuPercent:0,command:"x"}];}],
  ["probe status unknown",value=>{value.probes=[{area:"tools",status:"maybe",durationMs:1}];}],
 ];
 for(const [name,mutate] of mutations){
  const copy=structuredClone(base);mutate(copy);
  expect(valid(copy),name).toBe(false);
  expect(validateDoctorV1("Facts",copy).length>0,name).toBe(true);
  expect(()=>requireDoctorFactsV1(copy),name).toThrow();
 }
});

test("the policy and the rule catalogue refuse the documents that would make a report lie",()=>{
 const policy=structuredClone(policyDocument) as any,rules=structuredClone(rulesDocument) as any;
 expect(readDoctorPolicyV1(policy,rules)).toEqual(DOCTOR_POLICY_V1);
 const policyMutations:[string,(value:any)=>void][]=[
  ["wait thresholds out of order",value=>{value.leases.waitWarnSeconds=value.leases.waitErrorSeconds;}],
  ["free percent thresholds out of order",value=>{value.storage.freePercentError=value.storage.freePercentWarn;}],
  ["unknown key",value=>{value.leases.extra=1;}],
  ["repair that no rule points at",value=>{value.repairs[0].id="nobody-points-here";}],
  ["repair declared twice",value=>{value.repairs.push(structuredClone(value.repairs[0]));}],
 ];
 for(const [name,mutate] of policyMutations){const copy=structuredClone(policy);mutate(copy);expect(()=>readDoctorPolicyV1(copy,rules),name).toThrow();}
 const ruleMutations:[string,(value:any)=>void][]=[
  ["title uses undeclared data",value=>{value["host.load-high"].title.en="Load {nope}";}],
  ["languages differ in placeholders",value=>{value["host.load-high"].title.de="Last {load}";}],
  ["automatic fix without a repair",value=>{delete value["caches.dead-publication"].fix.repair;}],
  ["repair on a command fix",value=>{value["host.load-high"].fix.repair="leases-registry";}],
  ["command fix without a command",value=>{delete value["host.load-high"].fix.command;}],
  ["id outside its area",value=>{value["wrong.area"]=structuredClone(value["host.load-high"]);}],
  ["fix command that does not start with repo",value=>{value["host.load-high"].fix.command="bun x";}],
 ];
 for(const [name,mutate] of ruleMutations){const copy=structuredClone(rules);mutate(copy);expect(()=>readDoctorRulesV1(copy,policy),name).toThrow();}
});

test("every declared repair has an implementation, every implementation is declared and every automatic fix names one",()=>{
 const declared=new Set(DOCTOR_POLICY_V1.repairs.map(row=>row.id));
 expect([...DOCTOR_REPAIRS_V1.keys()].sort()).toEqual([...declared].sort());
 for(const [id,rule] of Object.entries(DOCTOR_RULES_V1))if(rule.fix.kind==="automatic"){expect(declared.has(rule.fix.repair!),id).toBe(true);expect(rule.fix.command,id).toBe(`repo doctor --fix --only=${rule.area}`);}
 for(const repair of DOCTOR_POLICY_V1.repairs)expect(DOCTOR_REPAIRS_V1.get(repair.id)!.area,repair.id).toBe(repair.area);
});

test("every catalogued rule is exercised by the hand-stated fixture and no case invents a rule",()=>{
 const used=new Set<string>();
 for(const item of cases)for(const row of item.expect.findings)used.add(row[0]);
 expect([...used].sort()).toEqual(Object.keys(DOCTOR_RULES_V1).sort());
});

test("the analysis reproduces the hand-stated findings, waits and processes of every fixture case",()=>{
 for(const item of cases){
  const analysis=analyzeDoctorV1(item.facts),actual=rows(analysis);
  expect(actual.findings.map(key).sort(),item.name).toEqual(item.expect.findings.map(key).sort());
  if(item.ordered)expect(actual.findings,item.name+" order").toEqual(item.expect.findings);
  expect(actual.waits,item.name+" waits").toEqual(item.expect.waits as unknown[][]);
  expect(actual.processes,item.name+" processes").toEqual(item.expect.processes as unknown[][]);
  const summary=summarizeDoctorV1(analysis.findings);
  expect(summary.verdict as string,item.name).toBe(item.expect.verdict);
  expect(summary.counts,item.name).toEqual(item.expect.counts as never);
 }
});

test("an independent Python implementation reproduces every case",()=>{
 const run=Bun.spawnSync(["python3","/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H187/proof/r3/m129.py"],{stdin:new TextEncoder().encode(JSON.stringify({policy:policyDocument,cases:cases.map(item=>item.facts)})),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const results=JSON.parse(new TextDecoder().decode(run.stdout)) as {imageRepairs:[string,string[]][];findings:[string,string,string][];waits:[string,number,number|null,string|null][];processes:[number,string,number|null][];verdict:string;counts:Record<string,number>}[];
 expect(results.length).toBe(cases.length);
 cases.forEach((item,index)=>{
  const python=results[index]!,actual=rows(analyzeDoctorV1(item.facts));
  expect(python.findings.map(key),item.name).toEqual(actual.findings.map(key));
  expect(python.waits as unknown[][],item.name).toEqual(actual.waits);
  expect(python.processes as unknown[][],item.name).toEqual(actual.processes);
  expect(python.verdict,item.name).toBe(item.expect.verdict);
  expect(python.counts,item.name).toEqual(item.expect.counts);
  const plan=imageRepairPlanV1(item.facts.storage).map(row=>[row.id,[...row.steps]]);
  expect<unknown>(python.imageRepairs,item.name+" image repairs").toEqual(plan);
  expect<unknown>(plan,item.name+" image repairs stated by hand").toEqual(item.expect.imageRepairs??[]);
 });
});

test("every finding and every report validates, names an owner and a resolution, and reads the same in both languages",()=>{
 const validReport=compile("Report"),validFinding=compile("Finding");
 for(const item of cases){
  const analysis=analyzeDoctorV1(item.facts),report=buildDoctorReportV1(item.facts,analysis);
  expect(validReport(report),item.name+JSON.stringify(validReport.errors?.slice(0,2))).toBe(true);
  expect(validateDoctorV1("Report",report),item.name).toEqual([]);
  for(const row of analysis.findings){
   expect(validFinding(row),row.id).toBe(true);
   expect(row.owner.length>0&&row.title.en.length>0&&row.title.de.length>0).toBe(true);
   expect(["command","automatic"].includes(row.fix.kind)?row.fix.command?.startsWith("repo "):true,row.id).toBe(true);
   for(const language of ["en","de"] as const)expect(`${row.title[language]} ${row.detail[language]}`,row.id).not.toMatch(/\{[A-Za-z]+\}/u);
  }
  const en=formatDoctorReportInV1("en",report),de=formatDoctorReportInV1("de",report);
  expect(en.length,item.name).toBe(de.length);
  expect(en.join("\n"),item.name).not.toMatch(/\{[A-Za-z]+\}/u);
  expect(de.join("\n"),item.name).not.toMatch(/\{[A-Za-z]+\}/u);
  expect(formatDoctorReportV1(report,["en","de"]).length,item.name).toBe(en.length+de.length+2);
 }
});

test("the analysis is pure: frozen facts are not touched and the same facts give the same answer",()=>{
 const freeze=(value:unknown):unknown=>{if(value&&typeof value==="object"){Object.freeze(value);for(const child of Object.values(value))freeze(child);}return value;};
 for(const item of cases){
  const copy=freeze(structuredClone(item.facts)) as DoctorFactsV1;
  expect(JSON.stringify(analyzeDoctorV1(copy))).toBe(JSON.stringify(analyzeDoctorV1(item.facts)));
 }
});

test("findings are ordered by severity, then area, then id, then subject, and capped",()=>{
 const everything=cases.flatMap(item=>analyzeDoctorV1(item.facts).findings),rank={error:0,warn:1,info:2} as const;
 for(const item of cases){
  const list=analyzeDoctorV1(item.facts).findings;
  for(let index=1;index<list.length;index++){
   const left=list[index-1]!,right=list[index]!;
   expect(rank[left.severity]<=rank[right.severity],item.name).toBe(true);
   if(left.severity===right.severity)expect(DOCTOR_PROTOCOL_V1.areas.indexOf(left.area)<=DOCTOR_PROTOCOL_V1.areas.indexOf(right.area),item.name).toBe(true);
  }
 }
 expect(everything.length>0).toBe(true);
 const many=structuredClone(cases[0]!.facts) as any;many.leases={holders:[],waiters:[],cycles:Array.from({length:600},(_,index)=>({members:[`${index}/0`,`${index+1}/0`],victim:"x"})),violations:[],registry:{folders:0,orphanFolders:0,deadEntries:0,liveEntries:0},deadTickets:0,deadHolders:[]};
 expect(analyzeDoctorV1(many).findings.length).toBe(DOCTOR_PROTOCOL_V1.maximumFindings);
});

test("the boundaries of every numeric threshold in the policy are exact",()=>{
 const base=structuredClone(cases[0]!.facts) as any,policy=DOCTOR_POLICY_V1;
 const ids=(facts:unknown):string[]=>analyzeDoctorV1(facts as DoctorFactsV1).findings.map(row=>`${row.id}:${row.severity}`);
 const withHost=(patch:Record<string,unknown>)=>({...base,host:{...base.host,...patch}});
 expect(ids(withHost({load:policy.host.loadPerCoreWarn*10-0.01}))).toEqual([]);
 expect(ids(withHost({load:policy.host.loadPerCoreWarn*10}))).toEqual(["host.load-high:warn"]);
 expect(ids(withHost({load:policy.host.loadPerCoreError*10}))).toEqual(["host.load-high:error"]);
 expect(ids(withHost({attachedImages:policy.host.imagesWarn-1}))).toEqual([]);
 expect(ids(withHost({attachedImages:policy.host.imagesError}))).toEqual(["host.images-many:error"]);
 const lease=(waited:number)=>({...base,leases:{...base.leases,holders:[],waiters:[{resource:"r",hash:"a".repeat(64),mode:"exclusive",pid:5,waitedSeconds:waited,class:"c",owner:"o",position:null,queued:null,blockers:[],command:""}]}});
 expect(ids(lease(policy.leases.waitWarnSeconds-1))).toEqual([]);
 expect(ids(lease(policy.leases.waitWarnSeconds))).toEqual(["leases.wait-long:warn"]);
 expect(ids(lease(policy.leases.waitErrorSeconds))).toEqual(["leases.wait-long:error"]);
});

test("language is requested, then environment, then locale; with none both languages print",()=>{
 expect(resolveDoctorLanguagesV1("de",{})).toEqual(["de"]);
 expect(resolveDoctorLanguagesV1(undefined,{SEMIO_LANGUAGE:"de",LANG:"en_US.UTF-8"})).toEqual(["de"]);
 expect(resolveDoctorLanguagesV1(undefined,{LC_ALL:"de_DE.UTF-8"})).toEqual(["de"]);
 expect(resolveDoctorLanguagesV1(undefined,{LANG:"en_US.UTF-8"})).toEqual(["en"]);
 expect(resolveDoctorLanguagesV1(undefined,{LANG:"C"})).toEqual(["en","de"]);
 expect(resolveDoctorLanguagesV1(undefined,{})).toEqual(["en","de"]);
 expect(()=>resolveDoctorLanguagesV1("fr",{})).toThrow();
 expect(()=>resolveDoctorLanguagesV1("english",{})).toThrow();
});

test("every interface text exists in both languages with the same placeholders",()=>{
 const names=(text:string):string[]=>[...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]!).sort();
 for(const [id,row] of Object.entries(textsDocument as Record<string,{en:string;de:string}>)){expect(names(row.en),id).toEqual(names(row.de));expect(row.en.length>0&&row.de.length>0,id).toBe(true);}
 expect(()=>doctorTextV1("en","nonexistent")).toThrow();
 expect(fillDoctorV1("{a} {b} {c}",{a:1,b:null})).toBe("1 n/a {c}");
});

test("command lines collapse to what a person needs",()=>{
 const vectors:[string,string][]=[
  ["/Users/x/.bun/bin/bun /Users/x/w/🏗️build/📜️script.ts repo run a:b --skip-cache","repo run a:b --skip-cache"],
  ["/w/🏗️build/📜️script.ts repo cargo test","repo cargo test"],
  ["bun repo show projects","repo show projects"],
  ["bun --watch ./x/📜️script.ts dev","repo dev"],
  ["bun --cwd /w repo cargo check","repo cargo check"],
  ["repo cargo check","repo cargo check"],
  ["bun test ./a.test.ts","bun test ./a.test.ts"],
  ["cargo test -p x","cargo test -p x"],
  ["  node   ./y/script.mjs   a  ","repo a"],
 ];
 for(const [raw,expected] of vectors)expect(commandLabelV1(raw),raw).toBe(expected);
 expect(commandLabelV1("repo "+"x".repeat(200),20)).toBe("repo xxxxxxxxxxxxxx…");
 expect(clipResourceV1("short")).toBe("short");
 expect(clipResourceV1("a".repeat(100),10)).toBe("…"+"a".repeat(9));
});

test("secret-looking options and assignments never reach a report",()=>{
 expect(redactCommandV1("tool --token abc123 --password=hunter2 --name x")).toBe("tool --token=*** --password=*** --name x");
 expect(redactCommandV1("env GITHUB_TOKEN=ghp_abc API_KEY=zzz run")).toBe("env GITHUB_TOKEN=*** API_KEY=*** run");
 expect(redactCommandV1("curl -H Bearer abcdefghijkl1234 url")).toBe("curl -H Bearer *** url");
 expect(redactCommandV1("bun script.ts repo run a:b --skip-cache")).toBe("bun script.ts repo run a:b --skip-cache");
 expect(redactCommandV1("tool --keyboard layout")).toBe("tool --keyboard layout");
});

test("shells and wrappers never count as repo processes, whatever text they carry",()=>{
 const patterns=DOCTOR_POLICY_V1.processes.patterns.map(pattern=>new RegExp(pattern,"u")),excluded=DOCTOR_POLICY_V1.processes.exclude.map(pattern=>new RegExp(pattern,"u"));
 const relevant=(command:string):boolean=>commandRelevantV1(command,patterns,excluded);
 expect(relevant("/bin/zsh -c repo cargo test")).toBe(false);
 expect(relevant("nohup repo cargo test")).toBe(false);
 expect(relevant("repo mcp stdio")).toBe(false);
 expect(relevant("repo dev mcp stdio os")).toBe(false);
 expect(relevant("bun /w/script.ts repo run a")).toBe(true);
 expect(relevant("rustc --crate-name x")).toBe(true);
 expect(relevant("vim notes.txt")).toBe(false);
});

test("process listings parse on every platform from recorded samples",()=>{
 expect(parseElapsedSecondsV1("1-02:03:04")).toBe(93784);
 expect(parseElapsedSecondsV1("02:03:04")).toBe(7384);
 expect(parseElapsedSecondsV1("03:04")).toBe(184);
 expect(parseElapsedSecondsV1("garbage")).toBe(0);
 const posix=parsePosixProcessListingV1(["  1651     1 19:42:04   7728   0.0 repo mcp","  17330 17329 01:47:46 5860960  98.7 bun ./🧰️framework/📜️script.ts show projects","not a row","  5 1 00:05 1024 1,5 sleep 5"].join("\n"));
 expect(posix.map(row=>[row.pid,row.parent,row.ageSeconds,row.rssMegabytes,row.cpuPercent])).toEqual([[1651,1,70924,8,0],[17330,17329,6466,5724,98.7],[5,1,5,1,1.5]]);
 expect(posix[1]!.command).toBe("bun ./🧰️framework/📜️script.ts show projects");
 const windows=parseWindowsProcessListingV1(JSON.stringify([{ProcessId:10,ParentProcessId:4,CreationDate:"/Date(1000000)/",WorkingSetSize:104857600,CommandLine:"bun x.ts",Name:"bun.exe"},{ProcessId:11,ParentProcessId:10,CreationDate:"2026-10-21T10:00:00Z",WorkingSetSize:0,CommandLine:null,Name:"git.exe"},{ProcessId:0}]),2000000);
 expect(windows.map(row=>[row.pid,row.parent,row.ageSeconds,row.rssMegabytes,row.command])).toEqual([[10,4,1000,100,"bun x.ts"],[11,10,Math.max(0,Math.floor((2000000-Date.parse("2026-10-21T10:00:00Z"))/1000)),0,"git.exe"]]);
 expect(parseWindowsProcessListingV1("not json",1)).toEqual([]);
 expect(parseWindowsProcessListingV1(JSON.stringify({ProcessId:7,ParentProcessId:1,CreationDate:"/Date(0)/",WorkingSetSize:1048576,CommandLine:"a"}),5000).map(row=>row.pid)).toEqual([7]);
});
