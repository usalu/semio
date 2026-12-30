import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createHash} from "node:crypto";
import {type StageRunResultV1,STAGE_RUN_PROTOCOL_V1,stageMirrorTreeV1,stageOverlayLockV1,stageOverlayNameV1,stageOverlayPathV1,stageTestV1,stageTypecheckV1,withStageOverlayV1} from "../🟦️.ts";
import {runStageCliV1,stageArgumentsV1} from "../⌨️command/🟦️.ts";
import {stageRunTextV1} from "../📖️texts/🟦️.ts";
import {landHashV1,landStageWriteV1,readLandPolicyV1} from "../../🟦️.ts";
import fixture from "./🔣️overlay-paths.json" with {type:"json"};

const oracle=join(import.meta.dir,"🐍️overlay-path.py");
const python=(...args:string[])=>JSON.parse(spawnSync("python3",["-I",oracle,...args],{encoding:"utf8"}).stdout);
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"stage-run-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("the overlay name and path equal the python oracle and the third-party sha256 (fixture, language-agnostic)",()=>{
 const rows=python("paths",join(import.meta.dir,"🔣️overlay-paths.json"));
 expect(rows.length).toBe(fixture.cases.length);
 for(const [index,row] of rows.entries()){
  expect(row.name).toBe(fixture.cases[index]?.name);
  expect(stageOverlayNameV1(row.stage,row.lane)).toBe(row.name);
  expect(row.name).toBe("st-"+row.name.slice(3,-7)+"-"+createHash("sha256").update(row.stage).digest("hex").slice(0,6));
  expect(row.name).toMatch(/^st-[A-Za-z0-9._-]+-[0-9a-f]{6}$/u);
  expect(stageOverlayPathV1(row.base,row.stage,row.lane)).toBe(row.path.split("/").join(row.path.includes("\\")?"\\":"/"));
 }
});

test("an overlay path longer than the declared maximum is a typed bilingual refusal",()=>{
 try{stageOverlayPathV1("/"+"x".repeat(80),"/s","L");throw new Error("no refusal");}catch(error){
  const refusal=error as {key:string;values:Record<string,string|number>};
  expect(refusal.key).toBe("stage-run.overlay.too-long");
  expect(stageRunTextV1("en","overlay.too-long",refusal.values)).toContain("allowed");
  expect(stageRunTextV1("de","overlay.too-long",refusal.values)).toContain("erlaubt");
 }
});

test("the mirror makes real folders: no sibling folder is a link, skipped members link to live, a refresh keeps inodes",scratch(async directory=>{
 const live=join(directory,"live"),clone=join(directory,"overlay");
 put(live,"✏️s/a/lib.rs","1\n");put(live,"✏️s/node_modules/dep/index.js","x\n");put(live,"✏️s/b/target/out.o","o\n");put(live,"✏️s/b/Cargo.toml","t\n");
 await stageMirrorTreeV1(join(live,"✏️s"),join(clone,"✏️s"),STAGE_RUN_PROTOCOL_V1.mirrorSkip);
 expect(lstatSync(join(clone,"✏️s")).isDirectory()).toBe(true);
 expect(lstatSync(join(clone,"✏️s/a")).isSymbolicLink()).toBe(false);
 expect(readFileSync(join(clone,"✏️s/a/lib.rs"),"utf8")).toBe("1\n");
 expect(lstatSync(join(clone,"✏️s/node_modules")).isSymbolicLink()).toBe(true);
 expect(lstatSync(join(clone,"✏️s/b/target")).isSymbolicLink()).toBe(true);
 expect(python("real",directory+"/overlay","✏️s")).toEqual([]);
 const before=lstatSync(join(clone,"✏️s/a/lib.rs")).ino;
 put(live,"✏️s/b/new.rs","n\n");rmSync(join(live,"✏️s/b/Cargo.toml"));
 await stageMirrorTreeV1(join(live,"✏️s"),join(clone,"✏️s"),STAGE_RUN_PROTOCOL_V1.mirrorSkip);
 expect(lstatSync(join(clone,"✏️s/a/lib.rs")).ino).toBe(before);
 expect(existsSync(join(clone,"✏️s/b/new.rs"))).toBe(true);
 expect(existsSync(join(clone,"✏️s/b/Cargo.toml"))).toBe(false);
 const stop=new AbortController();stop.abort();
 await expect(stageMirrorTreeV1(join(live,"✏️s"),join(clone,"✏️s"),[],stop.signal)).rejects.toThrow();
}));

test("a symlinked sibling in the oracle is reported (the shape that broke the farm tests)",scratch(async directory=>{
 mkdirSync(join(directory,"live/✏️s"),{recursive:true});mkdirSync(join(directory,"overlay"));
 symlinkSync(join(directory,"live/✏️s"),join(directory,"overlay/✏️s"));
 expect(python("real",join(directory,"overlay"),"✏️s")).toEqual(["✏️s"]);
}));

test("the overlay writer survives duplicate releases and recovers after process exit",scratch(async directory=>{
 const fixture=join(import.meta.dir,"overlay-writer.json"),overlay=join(directory,"o");
 const rows=JSON.parse(readFileSync(fixture,"utf8")) as [string,string,boolean][];
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"overlay-writer.py"),fixture,join(directory,"oracle.sqlite")],{encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(rows.map(row=>row[2]));
 const holders=new Map<string,()=>void>();
 for(const [action,name,expected] of rows){
  if(action==="release"){holders.get(name)!();continue;}
  if(expected)holders.set(name,stageOverlayLockV1(overlay));
  else expect(()=>stageOverlayLockV1(overlay)).toThrow();
 }
 const module=new URL("../🟦️.ts",import.meta.url).href;
 const child=()=>spawnSync(process.execPath,["-e",`import {stageOverlayLockV1} from ${JSON.stringify(module)};try{stageOverlayLockV1(process.argv[1]);process.exit(0)}catch(error){if(error.key==="stage-run.overlay.busy")process.exit(2);throw error}`,overlay],{encoding:"utf8",timeout:15000});
 const release=stageOverlayLockV1(overlay);
 try{expect(child().status).toBe(2);}finally{release();}
 expect(child().status).toBe(0);
 stageOverlayLockV1(overlay)();
}));

test("arguments: command, stage, files after --, language and refusals",()=>{
 expect(stageArgumentsV1(["test","s","--json","--language","de","--","a.ts","b.ts"])).toEqual({command:"test",stage:"s",files:["a.ts","b.ts"],json:true,resync:false,language:"de"});
 expect(stageArgumentsV1(["test","s","--resync"]).resync).toBe(true);
 expect(()=>stageArgumentsV1(["land","s"])).toThrow();
 expect(()=>stageArgumentsV1(["test","s","--x"])).toThrow();
 expect(()=>stageArgumentsV1(["test","s","--language","fr"])).toThrow();
});

const staged=(directory:string)=>{
 const live=join(directory,"live"),stage=join(directory,"stage");
 put(live,"🧰️framework/m/🟦️.ts","export const v=1;\n");put(live,"✏️s/c/Cargo.toml","[package]\n");put(live,"MODULE.bazel","\n");
 put(stage,"tree/🧰️framework/m/🟦️.ts","export const v=2;\n");put(stage,"tree/✏️s/c/new.txt","staged\n");
 writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{"🧰️framework/m/🟦️.ts":landHashV1(Buffer.from("export const v=1;\n")),"✏️s/c/new.txt":null},deletes:[]}));
 return {live,stage};
};

test("the staged overlay holds live plus stage, real sibling folders, and runs the gates once per file with progress",scratch(async directory=>{
 const {live,stage}=staged(directory),seen:string[]=[],lines:string[]=[],policy=readLandPolicyV1();
 const build=async(root:string,overlay:string,changeset:{entries:readonly {path:string}[]})=>{
  expect(changeset.entries.map(entry=>entry.path)).toEqual(["🧰️framework/m/🟦️.ts"]);
  put(overlay,"🧰️framework/m/🟦️.ts","export const v=2;\n");put(overlay,"MODULE.bazel","\n");
  mkdirSync(join(overlay,"✏️s"),{recursive:true});writeFileSync(join(overlay,".land-overlay"),"1\n");
 };
 const request={root:live,directory:stage,files:["🧰️framework/m/🟦️.ts"],language:"en" as const,environment:{},notice:(line:string)=>lines.push(line)};
 const run={rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy,build:build as never,tests:async(input:{overlay:string;files:readonly string[];state?:string})=>{seen.push(input.files[0]!);expect(lstatSync(join(input.overlay,"✏️s")).isSymbolicLink()).toBe(false);expect(readFileSync(join(input.overlay,"✏️s/c/new.txt"),"utf8")).toBe("staged\n");expect(readFileSync(join(input.overlay,"✏️s/c/Cargo.toml"),"utf8")).toBe("[package]\n");expect(input.state).toContain(".cache");return {passed:true,lines:["ok "+input.files[0]]};}};
 mkdirSync(join(live,".cache"),{recursive:true});
 const result=await stageTestV1(request,run);
 expect(result.status).toBe("passed");expect(seen).toEqual(["🧰️framework/m/🟦️.ts"]);
 expect(lines.some(line=>line.includes("(1/1)"))).toBe(true);
 expect(readFileSync(join(live,"🧰️framework/m/🟦️.ts"),"utf8")).toBe("export const v=1;\n");
 expect(existsSync(join(live,"✏️s/c/new.txt"))).toBe(false);
 const second=await stageTestV1({...request,notice:line=>lines.push(line)},run);
 expect(second.overlay).toBe(result.overlay);
 expect(lines.some(line=>line.includes("refreshed"))).toBe(true);
 const typed=await stageTypecheckV1(request,{...run,typecheck:async(overlay,files)=>({passed:false,lines:["TS1 "+files.join(",")]})});
 expect(typed.status).toBe("failed");expect(typed.lines[0]).toContain("🟦️.ts");
}));

test.skipIf(process.platform==="win32")("a staged real-folder replacement preserves executable bits and original bytes",scratch(async directory=>{
 const {live,stage}=staged(directory),path="✏️s/c/operation.sh",original="#!/bin/sh\nexit 0\n",replacement="#!/bin/sh\nexit 7\n";
 put(live,path,original);chmodSync(join(live,path),0o555);
 landStageWriteV1(live,stage,path,Buffer.from(replacement),live);
 await withStageOverlayV1({root:live,directory:stage,files:[],language:"en",environment:{}},{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"m")},async overlay=>{
  expect(createHash("sha256").update(readFileSync(join(overlay,path))).digest("hex")).toBe(createHash("sha256").update(replacement).digest("hex"));
  expect(lstatSync(join(overlay,path)).mode&0o111).toBe(lstatSync(join(live,path)).mode&0o111);
  expect(readFileSync(join(live,path),"utf8")).toBe(original);
 });
}));

test("stage verdicts preserve typed outcomes and cancellation during the final file",scratch(async directory=>{
 const {live,stage}=staged(directory),file="🧰️framework/m/🟦️.ts";
 const cases=JSON.parse(readFileSync(join(import.meta.dir,"test-verdicts.json"),"utf8")) as {runs:string[];status:StageRunResultV1["status"]}[];
 const db=new Database(":memory:");
 try{
  const verdict=db.query("SELECT CASE WHEN max(value='cancel') THEN 'cancelled' WHEN max(value IN ('failed','mixed')) THEN 'failed' WHEN max(value IN ('unavailable','expired','unverified')) THEN 'unverified' ELSE 'passed' END AS status FROM json_each(?)");
  for(const row of cases)expect(verdict.get(JSON.stringify(row.runs))).toEqual({status:row.status});
 }finally{db.close();}
 for(const row of cases){
  const stop=new AbortController(),runs=[...row.runs];
  const result=await stageTestV1({root:live,directory:stage,files:runs.map(()=>file),language:"en",environment:{},signal:stop.signal},{
   rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),
   build:async(_root,overlay)=>{put(overlay,file,"test");},
   tests:async()=>{
    const kind=runs.shift();
    if(kind==="cancel")stop.abort();
    return {passed:kind==="pass"||kind==="unavailable"||kind==="cancel",lines:kind==="failed"?[]:["runner output"],
     failures:kind==="mixed"?[{file,names:[],detail:"failed"}]:[],notVerified:kind==="unavailable"||kind==="mixed"?[{file,missing:"tool"}]:[],
     expired:kind==="expired"?[{file,holder:"busy"}]:[],unverified:kind==="unverified"};
   }
  });
  expect(result.status).toBe(row.status as typeof result.status);
  expect(runs).toEqual([]);
 }
}));

test("stage reports missing prerequisites and expired grants in the requested language",scratch(async directory=>{
 const {live,stage}=staged(directory),file="🧰️framework/m/🟦️.ts";
 const cases=JSON.parse(readFileSync(join(import.meta.dir,"incomplete-diagnostics.json"),"utf8")) as {language:"en"|"de";missing:string;expired:string}[];
 for(const row of cases){
  const progress:string[]=[];
  const result=await stageTestV1({root:live,directory:stage,files:[file],language:row.language,environment:{},notice:line=>progress.push(line)},{
   rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),
   build:async(_root,overlay)=>{put(overlay,file,"test");},
   tests:async request=>{
    request.notice?.(String(request.language));
    return {passed:false,lines:[],notVerified:[{file,missing:"compiler"}],expired:[{file,holder:"worker-1"}]};
   }
  });
  expect(result.status).toBe("unverified");
  expect(result.lines[0]).toContain(row.missing);
  expect(result.lines[0]).toContain("compiler");
  expect(result.lines[1]).toContain(row.expired);
  expect(result.lines[1]).toContain("worker-1");
  expect(progress).toContain(row.language);
 }
}));

test("a cancelled run stops between files and exits 130; a missing stage exits 2 with a bilingual refusal",scratch(async directory=>{
 const {live,stage}=staged(directory),out:string[]=[],errors:string[]=[];
 expect(await runStageCliV1(live,["test",join(directory,"nope"),"--language","de"],{},line=>out.push(line),{notice:line=>errors.push(line)})).toBe(2);
 expect(errors[0]).toContain("Kein Stage-Ordner");
 const stop=new AbortController();
 const result=await stageTestV1({root:live,directory:stage,files:["🧰️framework/m/🟦️.ts"],language:"en",environment:{},signal:stop.signal},{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),build:(async(_root:string,overlay:string)=>{put(overlay,"🧰️framework/m/🟦️.ts","x\n");stop.abort();}) as never}).catch(error=>error as {code:string});
 expect((result as {code:string}).code).toBe("cancelled");
 void withStageOverlayV1;
}));

test("a warm run applies only the rows of the journal (a change it does not report is not found), a refusing journal leads to a full walk, and the stage's own writes survive both",scratch(async directory=>{
 const {live,stage}=staged(directory),lines:string[]=[],policy=readLandPolicyV1();
 const stamp={epoch:"0123456789abcdef"};let seq=5,rows:readonly (readonly [string,number,string])[]=[],refuse=false;
 const journal={excluder:()=>()=>false,cursor:async()=>({...stamp,seq}),since:async()=>refuse?{exact:false as const,reason:"gap" as const}:{exact:true as const,cursor:{...stamp,seq:++seq},rows}};
 const build=async(_root:string,overlay:string)=>{put(overlay,"🧰️framework/m/🟦️.ts","export const v=2;\n");mkdirSync(join(overlay,"✏️s"),{recursive:true});writeFileSync(join(overlay,".land-overlay"),"1\n");};
 const request={root:live,directory:stage,files:["🧰️framework/m/🟦️.ts"],language:"en" as const,environment:{},notice:(line:string)=>lines.push(line)};
 const run={rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},overlayBase:join(directory,"base"),policy,journal:journal as never,build:build as never,tests:async()=>({passed:true,lines:[]})};
 mkdirSync(join(live,".cache"),{recursive:true});
 const first=await stageTestV1(request,run),overlay=first.overlay;
 expect(lines.some(line=>line.includes("full walk"))).toBe(true);
 expect(readFileSync(join(overlay,"✏️s/c/Cargo.toml"),"utf8")).toBe("[package]\n");
 expect(readFileSync(join(overlay,"✏️s/c/new.txt"),"utf8")).toBe("staged\n");
 put(live,"✏️s/c/Cargo.toml","[package]\nname=1\n");put(live,"✏️s/c/silent.txt","s\n");rows=[["m",0,"✏️s/c/Cargo.toml"]];
 lines.length=0;await stageTestV1(request,run);
 expect(lines.some(line=>line.includes("change journal"))).toBe(true);
 expect(readFileSync(join(overlay,"✏️s/c/Cargo.toml"),"utf8")).toBe("[package]\nname=1\n");
 expect(existsSync(join(overlay,"✏️s/c/silent.txt"))).toBe(false);
 expect(readFileSync(join(overlay,"✏️s/c/new.txt"),"utf8")).toBe("staged\n");
 refuse=true;lines.length=0;await stageTestV1(request,run);
 expect(lines.some(line=>line.includes("full walk"))).toBe(true);
 expect(readFileSync(join(overlay,"✏️s/c/silent.txt"),"utf8")).toBe("s\n");
 expect(readFileSync(join(overlay,"✏️s/c/new.txt"),"utf8")).toBe("staged\n");
 writeFileSync(join(stage,"tree/✏️s/c/new.txt"),"staged 2\n");refuse=false;rows=[];lines.length=0;
 await stageTestV1(request,run);
 expect(readFileSync(join(overlay,"✏️s/c/new.txt"),"utf8")).toBe("staged 2\n");
 rmSync(join(stage,"tree/✏️s/c/new.txt"));const j=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8"));delete j.bases["✏️s/c/new.txt"];writeFileSync(join(stage,"stage.json"),JSON.stringify(j));
 await stageTestV1(request,run);
 expect(existsSync(join(overlay,"✏️s/c/new.txt"))).toBe(false);
 put(live,"✏️s/c/Cargo.toml","[package]\nname=3\n");rows=[["m",0,"✏️s/c/Cargo.toml"]];
 const interrupted={...run,build:async()=>{throw new Error("interrupted refresh");}};
 await expect(stageTestV1(request,interrupted)).rejects.toThrow("interrupted refresh");
 put(live,"✏️s/c/silent.txt","s2\n");rows=[["m",0,"✏️s/c/Cargo.toml"],["m",0,"✏️s/c/silent.txt"]];
 lines.length=0;
 await stageTestV1(request,run);
 expect(lines.some(line=>line.includes("set aside"))).toBe(true);
 expect(lines.some(line=>line.includes("full walk"))).toBe(true);
 expect(readFileSync(join(overlay,"✏️s/c/Cargo.toml"),"utf8")).toBe(readFileSync(join(live,"✏️s/c/Cargo.toml"),"utf8"));
 expect(readFileSync(join(overlay,"✏️s/c/silent.txt"),"utf8")).toBe("s2\n");
 expect(existsSync(join(overlay,"✏️s/c/new.txt"))).toBe(false);
 lines.length=0;
 await stageTestV1(request,run);
 expect(lines.some(line=>line.includes("full walk"))).toBe(false);

}));
