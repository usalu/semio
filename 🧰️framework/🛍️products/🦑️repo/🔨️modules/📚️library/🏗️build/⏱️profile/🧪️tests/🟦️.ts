import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import "./👶️child.ts";
import {REPO_PROFILE_LEGEND_V1,REPO_PROFILE_PHASE_PATTERN_V1,createRepoProfileV1,readRepoProfileModeV1,profileCurrentPhaseV1,profileMarkV1,profileProgressV1,renderRepoProfileTableV1,repoProfileSpawnLabelV1,summarizeRepoProfileV1} from "../🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

const ajv=new Ajv({strict:false}),validate=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Profile"});
const clock=()=>{let time=0;return {now:()=>time,advance:(milliseconds:number)=>{time+=milliseconds;}};};
const grid=(records:readonly {id:number;parent:number;start:number;end:number}[],record:{id:number;start:number;end:number})=>{let covered=0;for(let t=record.start*2;t<record.end*2;t++)if(records.some(child=>child.parent===record.id&&t>=child.start*2&&t<child.end*2))covered++;return (record.end-record.start)-covered/2;};

test("Self time and coverage follow the fixture rows and an independent half millisecond grid",()=>{
 for(const item of fixture.summaries){
  const summary=summarizeRepoProfileV1(item.records,item.total);
  expect(summary.covered,item.name).toBe(item.expect.covered);expect(summary.uncovered,item.name).toBe(item.expect.uncovered);
  expect(summary.rows.map(row=>[row.phase,row.depth,row.start,row.duration,row.self]),item.name).toEqual(item.expect.rows);
  for(const row of summary.rows)expect(row.self,item.name+" grid "+row.phase).toBe(grid(item.records,item.records.find(record=>record.id===row.id)!));
  expect(validate({pid:1,...summary}),JSON.stringify(validate.errors)).toBe(true);
 }
});

test("A disabled profile returns the body result untouched and records nothing",async()=>{
 const profile=createRepoProfileV1({mode:"off"});
 expect(profile.phase("a.b",()=>7)).toBe(7);expect(await profile.phase("a.b",async()=>8)).toBe(8);
 profile.event("x",1);profile.mark("y");expect(profile.summary().rows).toEqual([]);
});

test("Synchronous, asynchronous and concurrent phases nest by asynchronous context",async()=>{
 const time=clock(),profile=createRepoProfileV1({mode:"json",now:time.now,write:()=>undefined});
 await profile.phase("outer",async()=>{
  time.advance(5);
  await Promise.all([profile.phase("inner.a",async()=>{time.advance(10);await Promise.resolve();}),profile.phase("inner.b",async()=>{await Promise.resolve();})]);
  time.advance(5);
  profile.phase("inner.c",()=>{time.advance(2);});
 });
 const rows=profile.summary().rows;
 expect(rows.map(row=>[row.phase,row.parent===0?"root":rows.find(parent=>parent.id===row.parent)!.phase,row.depth])).toEqual([["outer","root",0],["inner.a","outer",1],["inner.b","outer",1],["inner.c","outer",1]]);
 expect(rows[0]!.duration).toBe(22);expect(rows[0]!.self).toBe(10);
});

test("A failing body still closes its phase and rethrows",async()=>{
 const time=clock(),profile=createRepoProfileV1({mode:"json",now:time.now,write:()=>undefined});
 expect(()=>profile.phase("sync.fail",()=>{time.advance(3);throw new Error("boom");})).toThrow("boom");
 await expect(profile.phase("async.fail",async()=>{time.advance(4);throw new Error("late");})).rejects.toThrow("late");
 expect(profile.summary().rows.map(row=>[row.phase,row.duration])).toEqual([["sync.fail",3],["async.fail",4]]);
});

test("Phase names are neutral identifiers and the environment value is checked in both languages",()=>{
 const profile=createRepoProfileV1({mode:"json"});
 for(const name of ["Leases Open","öffnen","","a b","1a"])expect(()=>profile.phase(name,()=>0),name).toThrow("Erwartet");
 for(const [value,mode] of [[undefined,"off"],["","off"],["0","off"],["off","off"],["1","table"],["TRUE","table"],["tsv","table"],["json","json"]] as const)expect(readRepoProfileModeV1({SEMIO_REPO_PROFILE:value}),String(value)).toBe(mode);
 expect(()=>readRepoProfileModeV1({SEMIO_REPO_PROFILE:"verbose"})).toThrow(/Expected SEMIO_REPO_PROFILE=1\|json\|off.*Erwartet/);
});

test("The table output has one tab separated row per phase, a comment header and a total row",()=>{
 const time=clock(),profile=createRepoProfileV1({mode:"table",now:time.now,write:()=>undefined});
 profile.phase("a",()=>{time.advance(4);profile.mark("a.mark","detail");});time.advance(1);
 const lines=renderRepoProfileTableV1(profile.summary(),42).trimEnd().split("\n");
 expect(lines[0]).toBe("#repo-profile\tversion=1\tpid=42\tunit=ms");expect(lines[1]).toBe("#seq\tdepth\tphase\tstart\tduration\tself\tdetail");
 expect(lines.slice(2,-1).map(line=>line.split("\t").length)).toEqual([7,7]);expect(lines.at(-1)).toBe("#total\t5.0\tcovered\t4.0\tuncovered\t1.0");
 for(const key of ["seq","depth","phase","start","duration","self","detail"] as const){expect(REPO_PROFILE_LEGEND_V1[key].en.length).toBeGreaterThan(0);expect(REPO_PROFILE_LEGEND_V1[key].de).not.toBe(REPO_PROFILE_LEGEND_V1[key].en);expect(schema["x-legend"][key]).toEqual(REPO_PROFILE_LEGEND_V1[key]);}
});

test("A real process prints a schema valid JSON profile on exit and counts the child processes it starts",()=>{
 const program=fileURLToPath(new URL("./👶️child.ts",import.meta.url));
 const run=spawnSync(process.execPath,[program,"process"],{encoding:"utf8",env:{...process.env,SEMIO_REPO_PROFILE:"json"}});
 expect(run.status,run.stderr).toBe(0);
 const profile=JSON.parse(run.stderr.trim().split("\n").at(-1)!);
 expect(validate(profile),JSON.stringify(validate.errors)).toBe(true);
 expect(profile.rows.map((row:{phase:string})=>row.phase)).toEqual(["test.outer",expect.stringMatching(/^spawn\.bun/)]);
 expect(profile.rows[1].parent).toBe(profile.rows[0].id);expect(profile.rows[0].duration).toBeGreaterThanOrEqual(5);
 const off=spawnSync(process.execPath,[program,"process"],{encoding:"utf8",env:{...process.env,SEMIO_REPO_PROFILE:"0"}});
 expect(off.status,off.stderr).toBe(0);expect(off.stderr).toBe("");
});

test("Child process events are named after the program in a neutral spelling that is a valid phase name",()=>{
 for(const [command,label] of [["/usr/bin/vm_stat","spawn.vm-stat"],["sysctl","spawn.sysctl"],[["/usr/bin/hdiutil","info"],"spawn.hdiutil"],["C:\\\\tools\\\\Python3.11.exe","spawn.python3-11-exe"],["","spawn.unknown"],[[],"spawn.unknown"],["/opt/7z","spawn.x7z"]] as const){
  expect(repoProfileSpawnLabelV1(command),String(command)).toBe(label);expect(REPO_PROFILE_PHASE_PATTERN_V1.test(label),label).toBe(true);
 }
});

test("the profile names the phase started last also while it is off", async () => {
  const { profileCurrentPhaseV1, profilePhaseV1, profileMarkV1 } = await import("../🟨️.mjs");
  profilePhaseV1("lane.progress-first", () => 1);
  expect(profileCurrentPhaseV1()).toBe("lane.progress-first (done)");
  await profilePhaseV1("lane.progress-second", async () => { expect(profileCurrentPhaseV1()).toBe("lane.progress-second"); await Bun.sleep(1); });
  expect(profileCurrentPhaseV1()).toBe("lane.progress-second (done)");
  profileMarkV1("lane.progress-mark");
  expect(profileCurrentPhaseV1()).toBe("lane.progress-mark");
});

test("a phase names what it is working on only while it reports progress",()=>{
 profileMarkV1("source.capture");
 expect(profileCurrentPhaseV1()).toBe("source.capture");
 profileProgressV1("walked 32 files, now a/b.ts");
 expect(profileCurrentPhaseV1()).toBe("source.capture (walked 32 files, now a/b.ts)");
 profileMarkV1("source.served");
 expect(profileCurrentPhaseV1()).toBe("source.served");
});


test("a phase callback streams every finished phase, stays silent at flush and a round trip counts without naming a phase",()=>{
 const seen:string[]=[],written:string[]=[];let time=0;
 const profile=createRepoProfileV1({mode:"off",now:()=>time,write:text=>written.push(text),onPhase:record=>seen.push(record.phase+":"+(record.end-record.start))});
 expect(profile.enabled).toBe(true);
 profile.phase("a.b",()=>{time+=5;profile.mark("rt.graph-service");});
 profile.event("spawn.x",3);
 profile.flush();
 expect(seen).toEqual(["rt.graph-service:0","a.b:5","spawn.x:3"]);
 expect(written).toEqual([]);
});

test("SEMIO_DIAGNOSTICS=timing prints each finished phase at once and a round trip leaves the current phase alone",()=>{
 const program=fileURLToPath(new URL("./👶️child.ts",import.meta.url));
 const run=spawnSync(process.execPath,[program,"timing"],{encoding:"utf8",env:{...process.env,SEMIO_REPO_PROFILE:"off",SEMIO_DIAGNOSTICS:"timing"}});
 expect(run.status).toBe(0);expect(run.stdout.trim()).toBe("a.b (done)");
 const lines=run.stderr.split("\n").filter(line=>line.startsWith("[diagnostic:timing] "));
 expect(lines.map(line=>JSON.parse(line.slice(20)).phase)).toEqual(["rt.graph-service","a.b"]);
 const quiet=spawnSync(process.execPath,[program,"timing"],{encoding:"utf8",env:{...process.env,SEMIO_REPO_PROFILE:"off",SEMIO_DIAGNOSTICS:""}});
 expect(quiet.stderr).toBe("");
});

test.skipIf(!process.env.SEMIO_TEST_GRAPH_WORKER)("a private worker keeps both wire channels independent of the public profile mode",async()=>{
 const vectors=(await import("./🧫️fixtures/private-workers.json")).default;
 for(const row of vectors){
  const invoke=(mode:string)=>spawnSync(process.env.SEMIO_TEST_GRAPH_WORKER!,[row.argument],{env:{...process.env,SEMIO_REPO_PROFILE:mode},input:row.input,encoding:"utf8",timeout:5000});
  const reference=invoke("off");
  expect(reference.status,row.argument).toBe(row.status);
  if(row.status===0)expect(JSON.parse(reference.stdout)).toEqual({version:1,names:["one"]});
  for(const mode of ["1","json"]){
   const run=invoke(mode);
   expect([run.status,run.stdout,run.stderr],row.argument+" "+mode).toEqual([reference.status,reference.stdout,reference.stderr]);
  }
 }
});

test.skipIf(!process.env.SEMIO_TEST_NATIVE_HELP)("public profiles identify the sole native handler that served the command",async()=>{
 const {default: cases}=await import("./🧫️fixtures/native-handlers.json");
 for(const row of cases){
  const child=spawnSync(process.env.SEMIO_TEST_NATIVE_HELP!,row.args,{encoding:"utf8",env:{...process.env,SEMIO_REPO_PROFILE:"json",SEMIO_LANGUAGE:"en"}});
  expect(child.status,child.stderr).toBe(0);
  const documents=child.stderr.split("\n").filter(line=>line.startsWith("{")).map(line=>JSON.parse(line));
  const profile=documents.find(doc=>doc.pid===child.pid);
  expect(validate(profile)).toBe(true);
  expect(profile.rows.filter((frame:{phase:string})=>frame.phase==="cli.native.handler").map((frame:{detail:string})=>frame.detail)).toEqual([row.handler]);
  expect(profile.rows.some((frame:{phase:string;detail:string})=>frame.phase==="cli.native.served"&&frame.detail===row.owner)).toBe(true);
 }
});

test("a finished phase says it is done and never keeps the progress it reported",async()=>{
 const {profilePhaseV1}=await import("../🟨️.mjs");
 profilePhaseV1("lane.done-outer",()=>{profilePhaseV1("lane.done-inner",()=>{profileProgressV1("3 of 4");expect(profileCurrentPhaseV1()).toBe("lane.done-inner (3 of 4)");});expect(profileCurrentPhaseV1()).toBe("lane.done-inner");});
 expect(profileCurrentPhaseV1()).toBe("lane.done-inner (done)");
 await expect(profilePhaseV1("lane.done-failing",async()=>{throw Error("x");})).rejects.toThrow();
 expect(profileCurrentPhaseV1()).toBe("lane.done-failing (done)");
});
