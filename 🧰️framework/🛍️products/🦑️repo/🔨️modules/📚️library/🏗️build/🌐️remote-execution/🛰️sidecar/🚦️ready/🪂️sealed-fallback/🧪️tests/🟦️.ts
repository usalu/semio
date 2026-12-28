/** 🪂️ Contract: a readiness role whose live tree does not import (a half-replicated tree) starts from the newest intact sealed code snapshot, says so in `ready.json` (fallback, reason, both languages, running repo generation) and reports it as a blocker, and returns to the live tree once it imports cleanly; the choice, the cause line, the texts and the record patch equal the shared vectors and an independent Python model, and a real supervisor does it end to end.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {superviseGraphChildV1} from "../../../👷️agent/🟦️.ts";
import {SIDECAR_PROBED_MODULES_V1} from "../../../🟦️.ts";
import {sealRolesV1} from "../../../../../../../🤝️shared-worktree/🛡️resilience/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {createReadyFallbackV1,newestSealedSnapshotV1,probeLiveImportV1,readyFallbackReasonV1,readyFallbackTextV1,readyRecordPatchedV1,readySealedFailedV1,readySnapshotLibraryV1,readyStartChoiceV1,stampReadyRecordV1,type ReadyFallbackV1,type ReadyLiveProbeV1} from "../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const temporary=(prefix:string):string=>{const path=mkdtempSync(join(tmpdir(),prefix));scratch.push(path);return path;};
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const model=()=>{const run=spawnSync(testPythonV1()??"python3",["-I",here("../🐍️.py"),here("../../🧬️schema/🔣️.json"),here("../🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as {choices:{source:string;note:string}[];reasons:string[];texts:{en:string;de:string}[];patches:(Record<string,unknown>|null)[]}};

test("the choice, the cause line, the texts and the record patch equal the vectors and the independent Python model",()=>{
 const expected=model();
 vectors.choices.forEach((row,index)=>{
  const got=readyStartChoiceV1({crashes:row.crashes,ranMilliseconds:row.ranMilliseconds,active:row.active,probe:row.probe??undefined,snapshot:row.snapshot});
  expect(got,row.name).toEqual(row.expected as typeof got);expect(got,row.name).toEqual(expected.choices[index]! as typeof got);
 });
 vectors.reasons.forEach((row,index)=>{
  expect(readyFallbackReasonV1(row.output,row.exit),row.name).toBe(row.expected);expect(row.expected,row.name).toBe(expected.reasons[index]!);
 });
 vectors.texts.forEach((row,index)=>{
  const got=readyFallbackTextV1(row.note as "fallback"|"returned"|"refused",{reason:row.reason,digest:row.digest,...("role" in row)?{role:(row as {role:string}).role}:{},...("file" in row)?{file:(row as {file:string}).file}:{}});
  expect(got,row.name).toEqual({en:row.en,de:row.de});expect(got,row.name).toEqual(expected.texts[index]!);
 });
 vectors.sealedFailures.forEach((row,index)=>{
  const got=readySealedFailedV1({crashes:row.crashes,ranMilliseconds:row.ranMilliseconds,present:row.present});
  expect(got,row.name).toBe(row.expected);expect(got,row.name).toBe((expected as unknown as {sealedFailures:boolean[]}).sealedFailures[index]!);
 });
 vectors.patches.forEach((row,index)=>{
  const got=readyRecordPatchedV1(row.record,row.patch as never)??null;
  expect(got,row.name).toEqual(row.expected);expect(got,row.name).toEqual(expected.patches[index]!);
 });
 const long=readyFallbackReasonV1(`Error: ${"x".repeat(1000)}`,1);
 expect(long.length).toBe(schema.definitions.FallbackPolicy.const.maximumReasonCharacters);
});

const snapshot={digest:"a".repeat(64),createdMs:7,entry:"/snapshot/entry.ts"};
const torn:ReadyLiveProbeV1={clean:false,reason:"Cannot find module './🩹️torn/🟦️.ts'"};

test("two startup crashes with a torn live tree enter the snapshot, a snapshot stays until the live tree imports cleanly, then the role returns",async()=>{
 let clock=1000,probes=0,verdict:ReadyLiveProbeV1=torn;
 const control=createReadyFallbackV1({live:"/live/entry.ts",snapshot:async()=>snapshot,probe:async()=>{probes++;return verdict;},now:()=>clock,probeMilliseconds:100});
 expect((await control.start(null)).entry).toBe("/live/entry.ts");
 expect((await control.start({crashes:1,ranMilliseconds:50,exit:1})).note).toBe("live");expect(probes).toBe(0);
 const entered=await control.start({crashes:2,ranMilliseconds:50,exit:1});
 expect(entered).toMatchObject({entry:snapshot.entry,note:"fallback",fallback:{source:"sealed",digest:snapshot.digest,crashes:2,exit:1,reason:torn.reason,atMs:1000}});
 expect(entered.fallback!.en).toContain("Cannot find module");expect(entered.fallback!.de).toContain("lässt sich nicht importieren");
 expect(control.active()).toEqual(entered.fallback);
 expect(await control.tick()).toBe(false);probes=0;
 clock+=150;expect(await control.tick()).toBe(false);expect(probes).toBe(1);
 expect((await control.start({crashes:1,ranMilliseconds:10,exit:1})).entry).toBe(snapshot.entry);expect(probes).toBe(1);
 clock+=150;verdict={clean:true,reason:""};
 expect(await control.tick()).toBe(true);
 const back=await control.start(null);
 expect(back).toMatchObject({entry:"/live/entry.ts",fallback:null,note:"returned"});expect(back.text!.en).toContain("returns from the sealed code snapshot");
 expect(control.active()).toBeNull();
});

test("a clean probe is no import fault, and a torn tree without an intact snapshot says none and keeps the live entry",async()=>{
 const clean=createReadyFallbackV1({live:"/live/entry.ts",snapshot:async()=>snapshot,probe:async()=>({clean:true,reason:""})});
 expect((await clean.start({crashes:9,ranMilliseconds:10,exit:1})).note).toBe("live");expect(clean.active()).toBeNull();
 const none=createReadyFallbackV1({live:"/live/entry.ts",snapshot:async()=>undefined,probe:async()=>torn});
 const result=await none.start({crashes:2,ranMilliseconds:10,exit:1});
 expect(result).toMatchObject({entry:"/live/entry.ts",fallback:null,note:"none"});expect(result.text!.de).toContain("kein versiegelter Code-Snapshot");
});

const fallbackRecord:ReadyFallbackV1={version:1,source:"sealed",digest:snapshot.digest,createdMs:7,atMs:9,crashes:2,exit:1,reason:"boom",en:"e",de:"d"};

test("the stamp writes the fallback and the generation into the record of a role of older code and removes the fallback again; a missing record stays missing",async()=>{
 const directory=temporary("ready-stamp-"),file=join(directory,"ready.json");
 expect(await stampReadyRecordV1(file,{fallback:fallbackRecord})).toBe(false);expect(existsSync(file)).toBe(false);
 writeFileSync(file,JSON.stringify({version:1,origin:"g1-m06",state:"waiting",updatedMs:42}));
 expect(await stampReadyRecordV1(file,{fallback:fallbackRecord,generation:"b".repeat(64)})).toBe(true);
 expect(JSON.parse(readFileSync(file,"utf8"))).toEqual({version:1,origin:"g1-m06",state:"waiting",updatedMs:42,fallback:fallbackRecord,generation:"b".repeat(64)});
 expect(await stampReadyRecordV1(file,{fallback:null})).toBe(true);
 expect(JSON.parse(readFileSync(file,"utf8")).fallback).toBeUndefined();
 expect(readdirSync(directory)).toEqual(["ready.json"]);
 writeFileSync(file,"not json");expect(await stampReadyRecordV1(file,{fallback:null})).toBe(false);
 expect(schema.definitions.Fallback.required.every(key=>key in fallbackRecord)).toBe(true);
});

const seal=(root:string,digest:string,createdMs:number,files:Readonly<Record<string,string>>,damage?:string):string=>{
 const directory=join(root,".cache","f","k",digest.slice(0,12));
 for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(directory,"files",path)),{recursive:true});writeFileSync(join(directory,"files",path),damage===path?`${text}-torn`:text);}
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs,moduleRoot:"pkg",files:Object.entries(files).map(([path,text])=>({path,bytes:Buffer.byteLength(text),sha256:sha(text),executable:false}))}));
 return directory;
};

test("the newest intact snapshot is chosen, a snapshot that does not match its seal is skipped, and none intact is undefined",async()=>{
 const root=temporary("ready-snapshots-"),live=join(root,"pkg","sidecar","🟦️.ts"),files={"pkg/sidecar/🟦️.ts":"export const a=1;"};
 expect(await newestSealedSnapshotV1(root,live)).toBeUndefined();
 const older=seal(root,"1".repeat(64),100,files);
 seal(root,"2".repeat(64),200,files,"pkg/sidecar/🟦️.ts");
 expect(await newestSealedSnapshotV1(root,live)).toEqual({digest:"1".repeat(64),createdMs:100,entry:join(older,"files","pkg","sidecar","🟦️.ts")});
 seal(root,"3".repeat(64),300,files);
 expect((await newestSealedSnapshotV1(root,live))!.digest).toBe("3".repeat(64));
 rmSync(join(root,".cache","f","k"),{recursive:true});
 seal(root,"4".repeat(64),400,files,"pkg/sidecar/🟦️.ts");
 expect(await newestSealedSnapshotV1(root,live)).toBeUndefined();
});

test("a live tree whose snapshot code reads a definition its schema lacks still finds the newest intact snapshot, with the snapshot code of a sealed one that matches its seal",async()=>{
 const root=temporary("ready-torn-library-"),live=join(root,"pkg","sidecar","🟦️.ts"),library="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🟦️.ts";
 const whole=pathToFileURL(here("../../../../../../../🤝️shared-worktree/🛡️resilience/🟦️.ts")).href,files={"pkg/sidecar/🟦️.ts":"export const a=1;",[library]:`export * from ${JSON.stringify(whole)};`};
 const torn=join(root,"torn");mkdirSync(torn);writeFileSync(join(torn,"schema.json"),'{"definitions":{}}');writeFileSync(join(torn,"torn.ts"),'import schema from "./schema.json" with {type:"json"};export const missing=(schema.definitions as any).ServiceLogPolicy.const;');
 const broken=async():Promise<never>=>await import(pathToFileURL(join(torn,"torn.ts")).href) as never;
 await expect(broken()).rejects.toThrow("ServiceLogPolicy");
 expect(await readySnapshotLibraryV1(root,broken)).toBeUndefined();expect(await newestSealedSnapshotV1(root,live,{library:broken})).toBeUndefined();
 const good=seal(root,"1".repeat(64),100,files),chosen={digest:"1".repeat(64),createdMs:100,entry:join(good,"files","pkg","sidecar","🟦️.ts")};
 expect(await newestSealedSnapshotV1(root,live,{library:broken})).toEqual(chosen);
 seal(root,"2".repeat(64),200,files,library);
 seal(root,"3".repeat(64),300,{...files,[library]:"export const verifyCodeSnapshotV1=async()=>'damaged';"});
 expect(await newestSealedSnapshotV1(root,live,{library:broken,skip:new Set(["3".repeat(64)])})).toEqual(chosen);
 expect(await newestSealedSnapshotV1(root,live,{library:broken,skip:new Set(["1".repeat(64),"3".repeat(64)])})).toBeUndefined();
 expect(await readySnapshotLibraryV1(root)).toBe(await import("../../../../../../../🤝️shared-worktree/🛡️resilience/🟦️.ts"));
});

const tree=(root:string,state:"healthy"|"torn",module:string="🚦️ready"):string=>{
 const entry=join(root,"pkg","sidecar","🟦️.ts");
 mkdirSync(join(root,"pkg","sidecar",module),{recursive:true});
 writeFileSync(entry,`import "./${module}/🟦️.ts";import {appendFileSync} from "node:fs";if(import.meta.main){appendFileSync(process.env.STARTS!,import.meta.path+"\\n");const parent=process.ppid;setInterval(()=>{if(process.ppid!==parent)process.exit(0);},200);}`);
 writeFileSync(join(root,"pkg","sidecar",module,"🟦️.ts"),state==="healthy"?`export const ready=1;`:`import "./missing/🟦️.ts";export const ready=1;`);
 return entry;
};

test("the probe imports the entry and the role module in a fresh process: clean for a whole tree, the cause line for a torn one",async()=>{
 const root=temporary("ready-probe-"),entry=tree(root,"healthy");
 expect(await probeLiveImportV1(entry,"🚦️ready",{...process.env,STARTS:join(root,"starts")})).toEqual({clean:true,reason:""});
 tree(root,"torn");
 const torn=await probeLiveImportV1(entry,"🚦️ready",{...process.env,STARTS:join(root,"starts")});
 expect(torn.clean).toBe(false);expect(torn.reason.toLowerCase()).toContain("cannot find module");
});

test("a supervisor whose live tree is torn runs the role from the newest sealed snapshot, stamps the fallback into ready.json, reports a blocker, and returns to the live tree once it imports cleanly",async()=>{
 const root=temporary("ready-fallback-"),store=join(root,"store"),directory=join(store,"v1","origins","g1-m06"),file=join(directory,"ready.json"),starts=join(root,"starts");
 mkdirSync(directory,{recursive:true});writeFileSync(file,JSON.stringify({version:1,origin:"g1-m06",state:"waiting",ready:false,stage:null,updatedMs:Date.now(),beatMilliseconds:30000}));
 const entry=tree(root,"healthy");
 seal(root,"5".repeat(64),500,{"pkg/sidecar/🟦️.ts":readFileSync(entry,"utf8"),"pkg/sidecar/🚦️ready/🟦️.ts":"export const ready=1;"});
 tree(root,"torn");
 const controller=new AbortController(),lines:string[]=[];
 const supervisor=superviseGraphChildV1({root,environment:{...process.env,SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"g1-m06",STARTS:starts,SEMIO_FLEET_ROOT:root},signal:controller.signal,write:(line:string)=>lines.push(line)} as never,entry,"ready",{graceMilliseconds:300,silencePollMilliseconds:100,silenceGraceMilliseconds:600_000,fallbackProbeMilliseconds:200});
 const started=():string[]=>existsSync(starts)?readFileSync(starts,"utf8").split("\n").filter(Boolean):[];
 for(let wait=0;wait<200&&!started().some(path=>path.includes(join("f","k")));wait++)await Bun.sleep(100);
 expect(started().some(path=>path.includes(join(".cache","f","k","5".repeat(12))))).toBe(true);
 for(let wait=0;wait<100&&JSON.parse(readFileSync(file,"utf8")).fallback===undefined;wait++)await Bun.sleep(100);
 const sealed=JSON.parse(readFileSync(file,"utf8"));
 expect(sealed.fallback).toMatchObject({source:"sealed",digest:"5".repeat(64),crashes:2});
 expect(sealed.fallback.reason.toLowerCase()).toContain("cannot find module");
 expect(sealed.refusal.code).toBe("loop-failed");expect(sealed.refusal.en.toLowerCase()).toContain("ended with status 1: error: cannot find module");expect(sealed.fallback.en.length).toBeGreaterThan(0);expect(sealed.fallback.de).toContain("lässt sich nicht importieren");
 expect(lines.some(line=>line.includes("newest sealed code snapshot")&&line.includes("neuesten versiegelten Code-Snapshot"))).toBe(true);
 for(let wait=0;wait<100&&!existsSync(join(root,".🧬semio","🦑️repo","🚧️blockers"));wait++)await Bun.sleep(100);
 expect(readdirSync(join(root,".🧬semio","🦑️repo","🚧️blockers")).length).toBeGreaterThan(0);
 const before=started().length;
 tree(root,"healthy");
 for(let wait=0;wait<200&&!started().slice(before).some(path=>path===entry);wait++)await Bun.sleep(100);
 expect(started().slice(before).some(path=>path===entry)).toBe(true);
 for(let wait=0;wait<100&&JSON.parse(readFileSync(file,"utf8")).fallback!==undefined;wait++)await Bun.sleep(100);
 expect(JSON.parse(readFileSync(file,"utf8")).fallback).toBeUndefined();
 expect(lines.some(line=>line.includes("returns from the sealed code snapshot"))).toBe(true);
 controller.abort();await supervisor.stop();
},60_000);

test("a launcher whose agent does not import runs the agent from the newest sealed snapshot, stamps the fallback into ready.json and returns to the live tree once it imports",async()=>{
 const root=temporary("agent-fallback-"),store=join(root,"store"),directory=join(store,"v1","origins","g1-m21"),file=join(directory,"ready.json"),starts=join(root,"starts"),module="👷️agent";
 mkdirSync(directory,{recursive:true});writeFileSync(file,JSON.stringify({version:1,origin:"g1-m21",state:"waiting",ready:false,stage:null,updatedMs:Date.now(),beatMilliseconds:30000}));
 const entry=tree(root,"healthy",module),supervised=["🚦️ready","🕸️graph","🏊️pool","📮️spool"],children=Object.fromEntries(supervised.map(name=>[`pkg/sidecar/${name}/🟦️.ts`,"export const ready=1;"]));
 for(const name of supervised){mkdirSync(join(root,"pkg","sidecar",name),{recursive:true});writeFileSync(join(root,"pkg","sidecar",name,"🟦️.ts"),"export const ready=1;");}
 seal(root,"6".repeat(64),600,{"pkg/sidecar/🟦️.ts":readFileSync(entry,"utf8"),[`pkg/sidecar/${module}/🟦️.ts`]:"export const ready=1;",...children});
 tree(root,"torn",module);
 const script=join(root,"launcher.ts");
 writeFileSync(script,`import {runRemoteExecutionSidecarLauncherV1} from ${JSON.stringify(here("../../../🟦️.ts"))};await runRemoteExecutionSidecarLauncherV1("agent",process.argv[2]!,process.env);`);
 const launcher=Bun.spawn([process.execPath,script,entry],{stdout:"ignore",stderr:"pipe",cwd:root,env:{...process.env,STARTS:starts,SEMIO_FLEET_ROOT:root,SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"g1-m21",SEMIO_SIDECAR_FALLBACK_PROBE_MILLISECONDS:"300"}});
 const started=():string[]=>existsSync(starts)?readFileSync(starts,"utf8").split("\n").filter(Boolean):[];
 try{
  for(let wait=0;wait<400&&!started().some(path=>path.includes(join("f","k")));wait++)await Bun.sleep(100);
  expect(started().some(path=>path.includes(join(".cache","f","k","6".repeat(12))))).toBe(true);
  for(let wait=0;wait<100&&JSON.parse(readFileSync(file,"utf8")).fallback===undefined;wait++)await Bun.sleep(100);
  expect(JSON.parse(readFileSync(file,"utf8")).fallback).toMatchObject({source:"sealed",digest:"6".repeat(64)});
  tree(root,"healthy",module);
  for(let wait=0;wait<400&&!started().some(path=>path===entry);wait++)await Bun.sleep(100);
  expect(started().some(path=>path===entry)).toBe(true);
  for(let wait=0;wait<100&&JSON.parse(readFileSync(file,"utf8")).fallback!==undefined;wait++)await Bun.sleep(100);
  expect(JSON.parse(readFileSync(file,"utf8")).fallback).toBeUndefined();
  expect(launcher.exitCode,"the launcher lives").toBeNull();
 }finally{launcher.kill("SIGKILL");}
},90_000);

const probeTree=(root:string,digest:string,createdMs:number,state:"healthy"|"torn"):string=>{
 const directory=seal(root,digest,createdMs,{"pkg/sidecar/🟦️.ts":'import "./🚦️ready/🟦️.ts";',"pkg/sidecar/🚦️ready/🟦️.ts":state==="healthy"?"export const ready=1;":'import "./missing/🟦️.ts";export const ready=1;'});
 return join(directory,"files","pkg","sidecar","🟦️.ts");
};

test("a sealed snapshot that does not import is no place to stand: the newest one that imports is chosen, passed-over digests and a missing entry are skipped, and the probe is bounded",async()=>{
 const root=temporary("ready-probed-"),live=join(root,"pkg","sidecar","🟦️.ts"),probe=(entry:string)=>probeLiveImportV1(entry,"🚦️ready",process.env);
 const good=probeTree(root,"1".repeat(64),100,"healthy");
 probeTree(root,"2".repeat(64),200,"torn");
 probeTree(root,"3".repeat(64),300,"torn");
 expect((await newestSealedSnapshotV1(root,live,{probe}))).toEqual({digest:"1".repeat(64),createdMs:100,entry:good});
 expect((await newestSealedSnapshotV1(root,live))!.digest).toBe("3".repeat(64));
 expect((await newestSealedSnapshotV1(root,live,{probe,skip:new Set(["1".repeat(64)])}))).toBeUndefined();
 rmSync(good);
 expect(await newestSealedSnapshotV1(root,live,{probe})).toBeUndefined();
 const many=temporary("ready-bounded-");let probed=0;
 for(let index=1;index<=schema.definitions.FallbackPolicy.const.snapshotCandidates+2;index++)probeTree(many,String(index).repeat(64),index*100,"torn");
 await newestSealedSnapshotV1(many,join(many,"pkg","sidecar","🟦️.ts"),{probe:async()=>{probed++;return{clean:false,reason:"x"};}});
 expect(probed).toBe(schema.definitions.FallbackPolicy.const.snapshotCandidates);
});

test("a role that fails on its sealed snapshot too moves to the next qualifying snapshot, then back to the live tree, and never loops on one that does not carry it, for any role",async()=>{
 const first={digest:"a".repeat(64),createdMs:1,entry:"/s/a.ts"},second={digest:"b".repeat(64),createdMs:2,entry:"/s/b.ts"};
 let clock=1000,present=true;const asked:string[][]=[];
 const control=createReadyFallbackV1({role:"cache",live:"/live.ts",snapshot:async skip=>{asked.push([...skip!].map(digest=>digest[0]!));return [first,second].find(candidate=>!skip!.has(candidate.digest));},probe:async()=>torn,present:()=>present,now:()=>clock,probeMilliseconds:100000});
 const entered=await control.start({crashes:2,ranMilliseconds:10,exit:1});
 expect(entered).toMatchObject({entry:"/s/a.ts",note:"fallback"});expect(entered.text!.en).toContain("the role cache runs from");expect(entered.text!.de).toContain("die Rolle cache läuft");
 expect(await control.start({crashes:3,ranMilliseconds:10,exit:1})).toMatchObject({entry:"/s/a.ts",note:"live"});
 const moved=await control.start({crashes:4,ranMilliseconds:10,exit:1});
 expect(moved).toMatchObject({entry:"/s/b.ts",note:"fallback",fallback:{digest:second.digest}});expect(asked.at(-1)).toEqual(["a"]);
 present=false;
 const none=await control.start({crashes:5,ranMilliseconds:10,exit:1});
 expect(none).toMatchObject({entry:"/live.ts",fallback:null,note:"none"});expect(none.text!.en).toContain("the role cache keeps trying");expect(control.active()).toBeNull();
 present=true;clock+=schema.definitions.FallbackPolicy.const.refusedMilliseconds+1;
 expect(await control.start({crashes:2,ranMilliseconds:10,exit:1})).toMatchObject({entry:"/s/a.ts",note:"fallback"});
});

const roleTreeFiles=(whole:boolean):Record<string,string>=>({
 "pkg/sidecar/🟦️.ts":'import "./🚦️ready/🟦️.ts";',
 "pkg/sidecar/🚦️ready/🟦️.ts":'import data from "./🔣️.json" with {type:"json"};import{x}from"./x/🟦️.ts";export const ready=()=>[data,x,new URL("../🧪️fixture/🧫️f.json",import.meta.url)];',
 "pkg/sidecar/🚦️ready/x/🟦️.ts":"export const x=1;",
 ...whole?{"pkg/sidecar/🚦️ready/🔣️.json":"{}","pkg/sidecar/🧪️fixture/🧫️f.json":"{}"}:{},
});

test("only a snapshot whose closure for the role is whole is chosen, the others are refused naming the missing file in both languages, and the role stays on the live retry",async()=>{
 const root=temporary("ready-whole-"),live=join(root,"pkg","sidecar","🟦️.ts"),refused:{digest:string;file:string}[]=[];
 const hole=seal(root,"2".repeat(64),200,roleTreeFiles(false));
 const whole=seal(root,"1".repeat(64),100,roleTreeFiles(true));
 expect(await newestSealedSnapshotV1(root,live)).toMatchObject({digest:"2".repeat(64)});
 expect(await newestSealedSnapshotV1(root,live,{modules:["🚦️ready"],role:"ready",refused:row=>refused.push(row)})).toEqual({digest:"1".repeat(64),createdMs:100,entry:join(whole,"files","pkg","sidecar","🟦️.ts")});
 expect(refused).toEqual([{digest:"2".repeat(64),file:"pkg/sidecar/🚦️ready/🔣️.json"}]);
 writeFileSync(join(hole,"files","pkg","sidecar","🚦️ready","🔣️.json"),"{}");
 writeFileSync(join(hole,"sealed.json"),JSON.stringify({...JSON.parse(readFileSync(join(hole,"sealed.json"),"utf8")),files:[...JSON.parse(readFileSync(join(hole,"sealed.json"),"utf8")).files,{path:"pkg/sidecar/🚦️ready/🔣️.json",bytes:2,sha256:sha("{}"),executable:false}]}));
 refused.length=0;
 await newestSealedSnapshotV1(root,live,{modules:["🚦️ready"],refused:row=>refused.push(row)});
 expect(refused).toEqual([{digest:"2".repeat(64),file:"pkg/sidecar/🧪️fixture/🧫️f.json"}]);
 const only=temporary("ready-refused-"),entry=join(only,"pkg","sidecar","🟦️.ts");
 seal(only,"3".repeat(64),300,roleTreeFiles(false));
 const found:{digest:string;file:string}[]=[];
 const control=createReadyFallbackV1({role:"ready",live:entry,snapshot:async()=>{found.length=0;return newestSealedSnapshotV1(only,entry,{modules:["🚦️ready"],role:"ready",refused:row=>found.push(row)});},refusals:()=>found,probe:async()=>torn});
 const result=await control.start({crashes:2,ranMilliseconds:10,exit:1});
 expect(result).toMatchObject({entry,fallback:null,note:"none"});
 expect(result.text!.en).toContain("pkg/sidecar/🚦️ready/🔣️.json is missing");expect(result.text!.en).toContain("3".repeat(12));
 expect(result.text!.de).toContain("pkg/sidecar/🚦️ready/🔣️.json fehlt");expect(result.text!.de).toContain("Rolle ready");
});

test("the modules a role is probed with are the modules the schema declares for it, so the seal and the choice never disagree",()=>{
 expect(Object.fromEntries(Object.entries(SIDECAR_PROBED_MODULES_V1).map(([role,modules])=>[role,[...modules]]))).toEqual(JSON.parse(JSON.stringify(sealRolesV1.roles)));
});
