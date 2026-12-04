import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {limitsRunV1,validateLimitsPublishedV1,validateLimitsReportV1,type LimitsReportV1} from "../../🟦️.ts";
import type {JournalCursorV1} from "../../../📜️change-journal/🟦️.ts";
import {runLimitsCliV1} from "../../⌨️command/🟦️.ts";
import {limitsPublishV1,limitsWatchStateV1,limitsWatchStepV1,limitsWatchV1,limitsWatchedPathV1,type LimitsPublishedV1} from "../../👁️watch/🟦️.ts";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-watch-"));try{await storeGateV1.settle(directory);await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const body=(lines:number)=>Array.from({length:lines},(_,at)=>`pub const x${at}:u8=1;`).join("\n")+"\n";
const manifest=(name:string,limit:number)=>`[package]\nname="${name}"\nversion="0.1.0"\n\n[package.metadata.semio.rust-source-boundary]\nmaxSourceBytes=262144\nmaxSourceFiles=32\nmaxActiveLines=${limit}\n`;
const empty:LimitsReportV1={version:1,rows:[],counts:{near:0,over:0},files:0,manifests:0,aggregates:0,crates:0,peaks:0};
const feed=(batches:readonly (readonly {origin:string;atMs:number;path:string;operation:string}[])[])=>{let at=0;return (_store:string,cursor:JournalCursorV1|undefined)=>({events:batches[at++]??[],cursor:cursor??{}});};
const ME={root:"/r",origin:"g1-m01",store:"/s"};

test("only Rust sources and manifests can change a crate's closure",()=>{
 expect(["a/🦀️.rs","x/Cargo.toml","Cargo.toml","a/b.ts","a/Cargo.toml.bak","a/readme.md"].map(limitsWatchedPathV1)).toEqual([true,true,true,false,false,false]);
});

test("a step takes only this machine's saves, waits for the quiet time, and checks the paths of one burst in one run per step",async()=>{
 const runs:string[][]=[],notices:string[]=[],published:LimitsPublishedV1[]=[];let clock=10_000;
 const ports={now:()=>clock,journal:feed([[{origin:"g1-m01",atMs:9_000,path:"c/a.rs",operation:"put"},{origin:"g1-m01",atMs:9_500,path:"c/a.rs",operation:"put"},{origin:"g1-m01",atMs:9_990,path:"c/b.rs",operation:"put"},{origin:"g1-m02",atMs:9_000,path:"o/z.rs",operation:"put"},{origin:"g1-m01",atMs:9_000,path:"c/old.rs",operation:"delete"},{origin:"g1-m01",atMs:9_000,path:"c/note.md",operation:"put"}],[],[{origin:"g1-m01",atMs:12_500,path:"c/a.rs",operation:"put"}]]),run:async(_root:string,paths:readonly string[])=>{runs.push([...paths]);return {...empty,rows:[{kind:"crate" as const,subject:"c",value:90,limit:100,basisPoints:9000,status:"near" as const,detail:{unit:"c/src/lib.rs",set:"host",files:1,largest:"c/a.rs (90)"}}],counts:{near:1,over:0}};},publish:(_s:string,row:LimitsPublishedV1)=>{published.push(row);},notice:(line:string)=>{notices.push(line);}},state=limitsWatchStateV1();
 expect(await limitsWatchStepV1(ME,state,ports)).toEqual([]);
 expect([...state.pending.keys()].sort()).toEqual(["c/a.rs","c/b.rs"]);
 clock=11_950;expect(await limitsWatchStepV1(ME,state,ports)).toEqual(["c/a.rs"]);
 expect(runs).toEqual([["c/a.rs"]]);
 clock=12_000;expect(await limitsWatchStepV1(ME,state,ports)).toEqual(["c/b.rs"]);
 clock=15_000;expect(await limitsWatchStepV1(ME,state,ports)).toEqual(["c/a.rs"]);
 expect(runs).toEqual([["c/a.rs"],["c/b.rs"],["c/a.rs"]]);
 expect(published.length).toBe(3);expect(published.every(row=>validateLimitsPublishedV1(row).length===0&&row.origin==="g1-m01")).toBe(true);
 expect(notices.filter(line=>line.includes("NEAR crate c: 90 of 100 active lines")).length).toBe(3);expect(notices.some(line=>line.includes("NAHE Crate c: 90 von 100 aktiven Zeilen"))).toBe(true);
});

test("a burst of saves in one crate is measured once: the check runs per step, the crate once per run",scratch(async directory=>{
 write(directory,"c/Cargo.toml",manifest("burst",100));write(directory,"c/src/lib.rs",`mod a;\nmod b;\nmod d;\n`);write(directory,"c/src/a.rs",body(30));write(directory,"c/src/b.rs",body(30));write(directory,"c/src/d.rs",body(30));
 const reads:string[]=[],notices:string[]=[],now=20_000;
 const state=limitsWatchStateV1(),ports={now:()=>now,journal:feed([["a.rs","b.rs","d.rs"].map(name=>({origin:"g1-m01",atMs:1,path:"c/src/"+name,operation:"put"}))]),run:(root:string,paths:readonly string[])=>limitsRunV1(root,paths,{peaks:new Map(),telemetry:join(directory,"none"),read:async path=>{reads.push(path);try{return new Uint8Array(readFileSync(path));}catch{return null;}}}),publish:(store:string,row:LimitsPublishedV1)=>limitsPublishV1(store,row),notice:(line:string)=>{notices.push(line);}};
 const due=await limitsWatchStepV1({root:directory,origin:"g1-m01",store:directory},state,ports);
 expect(due).toEqual(["c/src/a.rs","c/src/b.rs","c/src/d.rs"]);
 const perFile=reads.filter(path=>path.endsWith("a.rs")).length;expect(perFile).toBeGreaterThan(0);expect(perFile).toBeLessThanOrEqual(6);
 expect(notices.find(line=>line.includes("crate burst"))).toContain("NEAR crate burst: 97 of 100 active lines");
 const file=join(directory,"v1/origins/g1-m01",policy.watch.file),published=JSON.parse(readFileSync(file,"utf8"));
 expect(validateLimitsPublishedV1(published)).toEqual([]);expect(published.report.rows.map((row:{subject:string})=>row.subject)).toEqual(["burst"]);expect(published.paths).toBe(3);
}));

test("a failing check or journal is a notice, never an error: saving and replication are not held",async()=>{
 const notices:string[]=[],state=limitsWatchStateV1();
 const broken={now:()=>50_000,journal:feed([[{origin:"g1-m01",atMs:1,path:"c/a.rs",operation:"put"}]]),run:async()=>{throw Error("disk gone");},notice:(line:string)=>{notices.push(line);}};
 expect(await limitsWatchStepV1(ME,state,broken)).toEqual([]);expect(notices).toEqual(["disk gone"]);
 expect(await limitsWatchStepV1(ME,state,{...broken,journal:()=>{throw Error("journal gone");}})).toEqual([]);expect(notices.at(-1)).toBe("journal gone");
 const quiet:string[]=[];expect(await limitsWatchStepV1(ME,limitsWatchStateV1(),{now:()=>1,journal:feed([[]]),notice:line=>quiet.push(line)})).toEqual([]);expect(quiet).toEqual([]);
});

test("the resident loop steps every poll interval and ends with the signal",async()=>{
 const control=new AbortController(),sleeps:number[]=[],steps:number[]=[];let calls=0;
 await limitsWatchV1(ME,{signal:control.signal,journal:()=>{steps.push(++calls);return {events:[],cursor:{}};},sleep:async milliseconds=>{sleeps.push(milliseconds);if(sleeps.length===3)control.abort();}});
 expect([steps,sleeps]).toEqual([[1,2,3],[2000,2000,2000]]);
});

test("the published record is written atomically beside the other records of the machine",scratch(directory=>{
 const record:LimitsPublishedV1={version:1,origin:"g1-m09",atMs:5,paths:2,report:empty};
 limitsPublishV1(directory,record);
 expect(JSON.parse(readFileSync(join(directory,"v1/origins/g1-m09/limits.json"),"utf8"))).toEqual(record);
 expect(validateLimitsPublishedV1({...record,extra:1}).length).toBeGreaterThan(0);expect(validateLimitsReportV1(record.report)).toEqual([]);
}));

test("a check of many crates is paged by the declared number, a page past the end is the last, and progress and cancellation are reported",scratch(async directory=>{
 for(const name of ["a","b","c","d","e"]){write(directory,`k/${name}/Cargo.toml`,manifest("p"+name,10));write(directory,`k/${name}/src/lib.rs`,body(9));}
 const small={...policy,crate:{...policy.crate,maximumCrates:2}},ports={peaks:new Map(),telemetry:join(directory,"none")};
 const first=await limitsRunV1(directory,["k"],ports,small),second=await limitsRunV1(directory,["k"],{...ports,page:2},small),last=await limitsRunV1(directory,["k"],{...ports,page:9},small);
 const names=(report:LimitsReportV1)=>report.rows.filter(row=>row.kind==="crate").map(row=>row.subject).sort();
 expect([names(first),names(second),names(last)]).toEqual([["pa","pb"],["pc","pd"],["pe"]]);
 expect([first.page,first.pages,last.page,last.pages,first.crates]).toEqual([1,3,3,3,2]);expect(validateLimitsReportV1(first)).toEqual([]);
 const seen:string[]=[],control=new AbortController();
 const cut=await limitsRunV1(directory,["k"],{...ports,signal:control.signal,progress:(measured,total)=>{seen.push(measured+"/"+total);if(measured===1)control.abort();}},small);
 expect(seen).toEqual(["0/2","1/2"]);expect(names(cut)).toEqual(["pa"]);
 const one=await limitsRunV1(directory,["k/a"],ports);expect(one.pages).toBeUndefined();
}));

test("the command pages with --page, refuses a bad page and a --watch with paths, and --watch without a machine record",scratch(async directory=>{
 write(directory,"c/Cargo.toml",manifest("cli",10));write(directory,"c/src/lib.rs",body(10));
 const out:string[]=[],run=(args:string[],watch={})=>{out.length=0;return runLimitsCliV1(directory,args,{SEMIO_LANGUAGE:"en"},line=>out.push(line),{directory,check:{peaks:new Map(),telemetry:join(directory,"none")},watch});};
 expect(await run(["c","--page","1"])).toBe(1);expect(out.join("\n")).toContain("OVER crate cli: 11 of 10");
 expect(await run(["c","--page","0"])).toBe(2);expect(await run(["c","--page","x"])).toBe(2);
 expect(await run(["--watch","c"])).toBe(2);expect(await run(["--watch","--strict"])).toBe(2);
 expect(await run(["--watch"])).toBe(2);expect(out.join("\n")).toContain("no machine record");
 write(directory,".cache/f/machine.json",JSON.stringify({originId:"g1-m77",storeRoot:directory}));
 const control=new AbortController(),code=await run(["--watch"],{signal:control.signal,sleep:async()=>control.abort(),journal:()=>({events:[],cursor:{}})});
 expect(code).toBe(0);expect(existsSync(join(directory,"v1/origins/g1-m77/limits.json"))).toBe(false);
}));

test("a publish to a store that does not answer the gate is refused with the reason in both languages and writes nothing",scratch(async directory=>{
 const store=join(directory,"not-mounted"),record:LimitsPublishedV1={version:1,origin:"g1-m09",atMs:5,paths:2,report:empty};
 await storeGateV1.settle(store);
 const text=storeGateV1.text(store)!;
 expect(()=>limitsPublishV1(store,record)).toThrow(text.en);
 expect(()=>limitsPublishV1(store,record)).toThrow(text.de);
 expect(existsSync(store)).toBe(false);
}));
